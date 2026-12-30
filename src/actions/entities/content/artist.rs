use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::db::Json;
use laravel::feature;
use laravel::model::MorphType;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, ensure_pending, find_change, is_root, merge_changed_fields, save_change,
    submission,
};
use crate::enums::{SubmissionStatus, SubmissionType};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Artist, DraftArtist, DraftArtistCreate, Submission, SubmissionChange};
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
    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,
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

        input.validate().await?;

        if let Some(submission_id) = input.submission_id {
            return Self::update_submission(submission_id, input, user).await;
        }

        if !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            if let (Some(id), Some(_)) = (id, input.submission_sources.as_ref()) {
                return Self::create_submission(id, input, user).await;
            }

            return Err(AppError::ForbiddenWithMessage("submission_id is required".into()));
        }

        let model = match id {
            Some(id) => Some(Artist::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<Artist>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    fn draft(submission_id: u64, input: &mut SaveArtistInput) -> DraftArtistCreate {
        let name = input.name.take().unwrap_or_default();

        DraftArtist::create()
            .submission_id(submission_id)
            .when_some(name.main, |b, v| b.name(Some(v)))
            .when_some(name.native, |b, v| b.name_native(Some(v)))
            .when_some(input.slug.take(), |b, v| b.slug(Some(v)))
            .when_defined(std::mem::take(&mut input.information), |b, v| b.information(v))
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

    async fn create_submission(id: u64, mut input: SaveArtistInput, user: &User) -> Result<u64, AppError> {
        if !feature::active(features::allow_submissions).await? {
            return Err(AppError::ForbiddenWithMessage(
                "Submissions are currently closed.".into(),
            ));
        }

        user.authorize(SubmissionPolicy::create, ()).await?;

        Artist::find_or_fail(id).await?;

        let changed_fields = Self::changed_fields(&input);
        let has_root = !changed_fields.is_empty();

        let tx = laravel::db::begin().await?;

        let mut submission = Submission::create()
            .subject_type(Some(MorphType::of::<Artist>()))
            .subject_id(Some(id))
            .changed_fields(Some(Json(changed_fields)))
            .user_id(Some(user.id))
            .sources(input.submission_sources.take().unwrap_or_default())
            .status(SubmissionStatus::Pending)
            .await?;

        if has_root {
            let draft = Self::draft(submission.id, &mut input).await?;

            submission
                .update()
                .draft_type(Some(MorphType::of::<DraftArtist>()))
                .draft_id(Some(draft.id))
                .await?;

            save_change::<Artist>(
                &submission,
                None,
                Some(id),
                SubmissionChange::create().artist_submission_id(Some(draft.id)),
            )
            .await?;
        }

        tx.commit().await?;

        Ok(submission.id)
    }

    async fn update_submission(submission_id: u64, mut input: SaveArtistInput, user: &User) -> Result<u64, AppError> {
        let changed_fields = Self::changed_fields(&input);
        let mut saved = submission_id;

        let tx = laravel::db::begin().await?;

        if !changed_fields.is_empty() || input.submission_sources.is_some() {
            let mut submission = submission(Some(submission_id), user).await?;
            let mut fields = None;

            if !changed_fields.is_empty() {
                let values = Self::draft(submission.id, &mut input);

                let root_edit =
                    input.change_id.is_none() && input.id.is_some() && input.id == submission.subject_of::<Artist>();

                let existing = match submission.draft_of::<DraftArtist>().filter(|_| root_edit) {
                    Some(draft) => {
                        let change = SubmissionChange::query()
                            .filter(SubmissionChange::submission_id.eq(submission.id))
                            .filter(SubmissionChange::artist_submission_id.eq(draft))
                            .first_or_fail()
                            .await?;

                        ensure_pending(change.status)?;

                        Some(change)
                    }
                    None if root_edit => None,
                    None => find_change::<Artist>(&submission, input.change_id).await?,
                };

                let root = root_edit || existing.as_ref().is_some_and(|change| is_root(&submission, change));

                if root {
                    fields = Some(merge_changed_fields(&submission, changed_fields));
                }

                let draft = match existing.as_ref().and_then(|change| change.artist_submission_id) {
                    Some(id) => DraftArtist::update_or_create(DraftArtist::id.eq(id), values).await?,
                    None => values.await?,
                };

                if root && submission.draft_id.is_none() {
                    submission
                        .update()
                        .draft_type(Some(MorphType::of::<DraftArtist>()))
                        .draft_id(Some(draft.id))
                        .await?;
                }

                save_change::<Artist>(
                    &submission,
                    existing,
                    input.id,
                    SubmissionChange::create().artist_submission_id(Some(draft.id)),
                )
                .await?;

                saved = draft.id;
            }

            submission
                .update()
                .when_some(fields, |b, v| b.changed_fields(Some(Json(v))))
                .when_some(input.submission_sources.take(), |b, v| b.sources(v))
                .await?;
        }

        if input.status.is_some() || !input.moderator_id.0.is_missing() || !input.moderator_notes.0.is_missing() {
            let mut submission = Submission::query()
                .filter(Submission::id.eq(submission_id))
                .filter(SubmissionType::Artist.condition())
                .lock_for_update()
                .first_or_fail()
                .await?;

            if input.status == Some(SubmissionStatus::Locked)
                && input.moderator_id.0.is_missing()
                && input.moderator_notes.0.is_missing()
            {
                user.authorize(SubmissionPolicy::create_direct_entities, ()).await?;
            } else {
                user.authorize(SubmissionPolicy::review, &submission).await?;
            }

            submission
                .update()
                .when_some(input.status, |b, v| {
                    b.status(v).finished_at(v.is_finished().then(laravel::now))
                })
                .when_defined(input.moderator_id, |b, v| b.moderator_id(v))
                .when_defined(input.moderator_notes, |b, v| b.moderator_notes(v))
                .await?;
        }

        tx.commit().await?;

        Ok(saved)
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
