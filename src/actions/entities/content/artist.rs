use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::db::Json;
use laravel::feature;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::authorize_submission;
use crate::enums::{SubmissionStatus, SubmissionType};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Artist, DraftArtist, Submission};
use crate::policies::content::artist::ArtistPolicy;
use crate::policies::user::submission::SubmissionPolicy;
use crate::{AppError, features};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveArtistInput")]
pub struct SaveArtistInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub name: Option<ArtistNameInput>,

    #[validate(min_length(1), max_length(255))]
    pub slug: Option<String>,

    pub information: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(5000))]
    pub submission_sources: Option<String>,
    pub submission_id: Option<u64>,
    #[validate(max_length(5000))]
    pub moderator_notes: Sometimes<Option<String>>,
    pub moderator_id: Sometimes<Option<u64>>,
    pub status: Option<SubmissionStatus>,
}

#[derive(Default, InputObject, Validate, Deserialize)]
#[graphql(name = "ArtistNameInput")]
pub struct ArtistNameInput {
    #[validate(min_length(1), max_length(255))]
    pub main: Option<String>,

    #[validate(min_length(1), max_length(255))]
    pub native: Option<String>,
}

pub struct SaveArtistAction;

impl SaveArtistAction {
    pub async fn save(id: Option<u64>, mut input: SaveArtistInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if let Some(submission_id) = input.submission_id {
            return Self::review_submission(submission_id, input, user).await;
        }

        if !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            if let (Some(id), Some(_)) = (id, input.submission_sources.as_ref()) {
                return Self::create_submission(id, input, user).await;
            }

            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(Artist::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(input: SaveArtistInput, user: &User) -> Result<u64, AppError> {
        authorize_submission(user).await?;

        let name = input.name.as_ref();

        let draft = DraftArtist::create()
            .name(name.and_then(|value| value.main.as_deref()))
            .name_native(name.and_then(|value| value.native.as_deref()))
            .slug(input.slug.as_deref())
            .when_defined(input.information, |b, v| b.information(v))
            .await?;

        Ok(draft.id)
    }

    fn changed_fields(input: &SaveArtistInput) -> Vec<String> {
        let name = input.name.as_ref();

        [
            ("name.main", name.is_some_and(|value| value.main.is_some())),
            ("name.native", name.is_some_and(|value| value.native.is_some())),
            ("slug", input.slug.is_some()),
            ("information", !input.information.0.is_missing()),
        ]
        .into_iter()
        .filter(|(_, changed)| *changed)
        .map(|(field, _)| field.to_owned())
        .collect()
    }

    async fn create_submission(id: u64, input: SaveArtistInput, user: &User) -> Result<u64, AppError> {
        if !feature::active(features::allow_submissions).await? {
            return Err(AppError::ForbiddenWithMessage(
                "Submissions are currently closed.".into(),
            ));
        }

        user.authorize(SubmissionPolicy::create, ()).await?;

        Artist::find_or_fail(id).await?;

        let changed_fields = Self::changed_fields(&input);

        let tx = laravel::db::begin().await?;

        let name = input.name.as_ref();

        let draft = DraftArtist::create()
            .name(name.and_then(|value| value.main.as_deref()))
            .name_native(name.and_then(|value| value.native.as_deref()))
            .slug(input.slug.as_deref())
            .when_defined(input.information, |b, v| b.information(v))
            .await?;

        let submission = Submission::create()
            .r#type(SubmissionType::Artist)
            .artist_id(Some(id))
            .artist_submission_id(Some(draft.id))
            .changed_fields(Some(Json(changed_fields)))
            .user_id(Some(user.id))
            .sources(input.submission_sources.unwrap_or_default())
            .status(SubmissionStatus::Pending)
            .await?;

        tx.commit().await?;

        Ok(submission.id)
    }

    async fn review_submission(submission_id: u64, input: SaveArtistInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let mut submission = Submission::query()
            .filter(Submission::id.eq(submission_id))
            .filter(Submission::r#type.eq(SubmissionType::Artist))
            .lock_for_update()
            .first_or_fail()
            .await?;

        user.authorize(SubmissionPolicy::update, &submission).await?;

        submission
            .update()
            .when_some(input.status, |b, v| b.status(v))
            .when_defined(input.moderator_id, |b, v| b.moderator_id(v))
            .when_defined(input.moderator_notes, |b, v| b.moderator_notes(v))
            .when_some(
                input.status.filter(|status| *status != SubmissionStatus::Pending),
                |b, _| b.finished_at(Some(laravel::now())),
            )
            .await?;

        tx.commit().await?;

        Ok(submission_id)
    }

    async fn save_published(artist: Option<Artist>, input: SaveArtistInput, user: &User) -> Result<Artist, AppError> {
        user.authorize(ArtistPolicy::create, ()).await?;

        let name = input.name.as_ref();

        let values = Artist::create()
            .when_some(name.and_then(|value| value.main.as_deref()), |b, v| b.name(v))
            .when_some(name.and_then(|value| value.native.as_deref()), |b, v| b.name_native(v))
            .when_some(input.slug, |b, v| b.slug(v))
            .when_defined(input.information, |b, v| b.information(v));

        let artist = match artist {
            Some(artist) => Artist::update_or_create(Artist::id.eq(artist.id), values).await?,
            None => values.await?,
        };

        Ok(artist)
    }

    pub async fn delete(artist: Artist, _user: &User) -> Result<(), AppError> {
        artist.delete().await?;

        Ok(())
    }
}
