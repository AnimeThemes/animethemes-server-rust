use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::db::Json;
use laravel::feature;
use laravel::validation::{Sometimes as LaravelSometimes, Validate};
use serde::Deserialize;

use crate::actions::entities::BuilderExt;
use crate::enums::content::{AnimeFormat, AnimeSeason};
use crate::enums::{SubmissionStatus, SubmissionType};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Anime, DraftAnime, Submission};
use crate::policies::content::anime::AnimePolicy;
use crate::policies::user::submission::SubmissionPolicy;
use crate::{AppError, features};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeInput")]
pub struct SaveAnimeInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub title: Option<AnimeTitleInput>,

    #[validate(min_length(1), max_length(255))]
    pub slug: Option<String>,

    pub season: Sometimes<Option<AnimeSeason>>,

    #[validate(min_value(1900), max_value(2100))]
    pub year: Sometimes<Option<i32>>,

    pub format: Sometimes<Option<AnimeFormat>>,

    #[validate(min_length(1), max_length(5000))]
    pub synopsis: Sometimes<Option<String>>,

    #[validate(max_length(10000))]
    pub mod_notes: Sometimes<Option<String>>,

    // Submission
    pub submission_sources: Option<String>,
    pub submission_id: Option<u64>,
    pub moderator_notes: Sometimes<Option<String>>,
    pub moderator_id: Sometimes<Option<u64>>,
    pub status: Option<SubmissionStatus>,
}

#[derive(InputObject, Validate, Default, Deserialize)]
#[graphql(name = "AnimeTitleInput")]
pub struct AnimeTitleInput {
    #[validate(min_length(1), max_length(255))]
    pub romaji: Option<String>,

    #[validate(min_length(1), max_length(255))]
    pub english: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(255))]
    pub native: Sometimes<Option<String>>,
}

pub struct SaveAnimeAction;

impl SaveAnimeAction {
    pub async fn save(id: Option<u64>, mut input: SaveAnimeInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if let Some(submission_id) = input.submission_id {
            return Self::review_submission(submission_id, input, user).await;
        }

        if user
            .authorize(SubmissionPolicy::create_direct_entities, ())
            .await
            .is_err()
        {
            return Self::create_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(Anime::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    fn changed_fields(input: &SaveAnimeInput) -> Vec<String> {
        let title = input.title.as_ref();

        [
            ("title.romaji", title.is_some_and(|value| value.romaji.is_some())),
            (
                "title.english",
                title.is_some_and(|value| !value.english.0.is_missing()),
            ),
            ("title.native", title.is_some_and(|value| !value.native.0.is_missing())),
            ("slug", input.slug.is_some()),
            ("season", !input.season.0.is_missing()),
            ("year", !input.year.0.is_missing()),
            ("format", !input.format.0.is_missing()),
            ("synopsis", !input.synopsis.0.is_missing()),
        ]
        .into_iter()
        .filter(|(_, changed)| *changed)
        .map(|(field, _)| field.to_owned())
        .collect()
    }

    async fn create_submission(id: Option<u64>, input: SaveAnimeInput, user: &User) -> Result<u64, AppError> {
        if !feature::active(features::allow_submissions).await? {
            return Err(AppError::ForbiddenWithMessage(
                "Submissions are currently closed.".into(),
            ));
        }

        user.authorize(SubmissionPolicy::create, ()).await?;

        let changed_fields = Self::changed_fields(&input);

        let tx = laravel::db::begin().await?;
        let title = input.title.unwrap_or_default();

        let draft = DraftAnime::create()
            .when_some(title.romaji, |b, v| b.title(Some(v)))
            .when_defined(title.english, |b, v| b.title_english(v))
            .when_defined(title.native, |b, v| b.title_native(v))
            .when_some(input.slug, |b, v| b.slug(Some(v)))
            .when_defined(input.season, |b, v| b.season(v))
            .when_defined(input.year, |b, v| b.year(v))
            .when_defined(input.format, |b, v| b.format(v))
            .when_defined(input.synopsis, |b, v| b.synopsis(v))
            .await?;

        let submission = Submission::create()
            .anime_id(id)
            .r#type(SubmissionType::Anime)
            .anime_submission_id(Some(draft.id))
            .changed_fields(Some(Json(changed_fields)))
            .user_id(Some(user.id))
            .sources(input.submission_sources.unwrap_or_default())
            .status(SubmissionStatus::Pending)
            .await?;

        tx.commit().await?;

        Ok(submission.id)
    }

    async fn review_submission(submission_id: u64, input: SaveAnimeInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let mut submission = Submission::query()
            .filter(Submission::id.eq(submission_id))
            .filter(Submission::r#type.eq(SubmissionType::Anime))
            .lock_for_update()
            .first_or_fail()
            .await?;

        user.authorize(SubmissionPolicy::update, &submission).await?;

        submission
            .update()
            .when_some(input.status, |b, v| b.status(v))
            .when_some(input.id, |b, v| b.anime_id(v))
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

    async fn save_published(anime: Option<Anime>, input: SaveAnimeInput, user: &User) -> Result<Anime, AppError> {
        user.authorize(AnimePolicy::create, ()).await?;

        let title = input.title.as_ref();

        let values = Anime::create()
            .when_some(title.and_then(|t| t.romaji.as_deref()), |b, v| b.title(v))
            .when_defined(
                title.map_or(Sometimes(LaravelSometimes::Missing), |t| t.english.clone()),
                |b, v| b.title_english(v),
            )
            .when_defined(
                title.map_or(Sometimes(LaravelSometimes::Missing), |t| t.native.clone()),
                |b, v| b.title_native(v),
            )
            .when_some(input.slug, |b, v| b.slug(v))
            .when_defined(input.season, |b, v| b.season(v))
            .when_defined(input.year, |b, v| b.year(v))
            .when_defined(input.format, |b, v| b.format(v))
            .when_defined(input.synopsis, |b, v| b.synopsis(v))
            .when_defined(input.mod_notes, |b, v| b.mod_notes(v));

        let anime = match anime {
            Some(anime) => Anime::update_or_create(Anime::id.eq(anime.id), values).await?,
            None => values.await?,
        };

        Ok(anime)
    }

    pub async fn delete(anime: Anime, _user: &User) -> Result<(), AppError> {
        anime.delete().await?;

        Ok(())
    }
}
