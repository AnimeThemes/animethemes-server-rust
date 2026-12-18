use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{check_anime, check_linked_draft, comparison, submission};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{
    DraftEntry, Entry, SubmissionAnimeComparison, SubmissionAnimeComparisonType, SubmissionAnimeEdge, Theme,
};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveEntryInput")]
pub struct SaveEntryInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub theme_id: Option<u64>,

    pub theme_submission_id: Option<u64>,

    #[validate(min_length(1), max_length(100))]
    pub episodes: Sometimes<Option<String>>,

    #[validate(min_length(1), max_length(500))]
    pub notes: Sometimes<Option<String>>,

    pub nsfw: Option<bool>,

    pub spoiler: Option<bool>,

    #[validate(min_value(1), max_value(100))]
    pub version: Option<i32>,
}

pub struct SaveEntryAction;

impl SaveEntryAction {
    pub async fn save(id: Option<u64>, input: SaveEntryInput, user: &User) -> Result<u64, AppError> {
        if input.submission_id.is_some() || !user.is_moderator() {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(Entry::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(id: Option<u64>, input: SaveEntryInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let current = match id {
            Some(id) => Some(Entry::find_or_fail(id).await?),
            None => None,
        };

        let theme_id = input.theme_id.or_else(|| current.as_ref().map(|entry| entry.theme_id));

        if let Some(id) = theme_id {
            check_anime(&submission, Some(Theme::find_or_fail(id).await?.anime_id))?;
        }

        if let Some(entry) = &current {
            check_anime(&submission, Some(Theme::find_or_fail(entry.theme_id).await?.anime_id))?;
        }

        if let Some(id) = input.theme_submission_id {
            check_linked_draft(
                &submission,
                SubmissionAnimeComparisonType::Theme,
                SubmissionAnimeEdge::theme_submission_id.eq(Some(id)),
            )
            .await?;
        }

        if theme_id.is_none() && input.theme_submission_id.is_none() {
            return Err(AppError::ForbiddenWithMessage(
                "A theme is required for an entry submission.".into(),
            ));
        }

        let draft = DraftEntry::create()
            .version(input.version)
            .nsfw(input.nsfw)
            .spoiler(input.spoiler)
            .when_defined(input.episodes, |b, v| b.episodes(v))
            .when_defined(input.notes, |b, v| b.notes(v))
            .await?;

        comparison(
            &submission,
            SubmissionAnimeComparisonType::Entry,
            SubmissionAnimeComparison::create().theme_id(theme_id).entry_id(id),
            SubmissionAnimeEdge::create()
                .theme_submission_id(input.theme_submission_id)
                .entry_submission_id(Some(draft.id)),
        )
        .await?;

        tx.commit().await?;

        Ok(draft.id)
    }

    async fn save_published(entry: Option<Entry>, mut input: SaveEntryInput, _user: &User) -> Result<Entry, AppError> {
        input.id = entry.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = Entry::create()
            .when_some(input.theme_id, |b, v| b.theme_id(v))
            .when_some(input.spoiler, |b, v| b.spoiler(v))
            .when_some(input.nsfw, |b, v| b.nsfw(v))
            .when_some(input.version, |b, v| b.version(v))
            .when_defined(input.episodes, |b, v| b.episodes(v))
            .when_defined(input.notes, |b, v| b.notes(v));

        let entry = match entry {
            Some(entry) => Entry::update_or_create(Entry::id.eq(entry.id), values).await?,
            None => values.await?,
        };

        Ok(entry)
    }

    pub async fn delete(entry: Entry, _user: &User) -> Result<(), AppError> {
        entry.delete().await?;

        Ok(())
    }
}
