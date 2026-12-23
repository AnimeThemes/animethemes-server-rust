use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{DraftEntry, DraftTheme, Entry, SubmissionChange, Theme};
use crate::policies::content::entry::EntryPolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveEntryInput")]
pub struct SaveEntryInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    #[validate(exists(Theme::id))]
    pub theme_id: Option<u64>,

    #[validate(exists(DraftTheme::id))]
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
    pub async fn save(id: Option<u64>, mut input: SaveEntryInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(Entry::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<Entry>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(id: Option<u64>, input: SaveEntryInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = find_change::<Entry>(&submission, input.change_id).await?;

        let values = DraftEntry::create()
            .submission_id(submission.id)
            .version(input.version)
            .nsfw(input.nsfw)
            .spoiler(input.spoiler)
            .when_defined(input.episodes, |b, v| b.episodes(v))
            .when_defined(input.notes, |b, v| b.notes(v));

        let draft = match existing.as_ref().and_then(|edge| edge.entry_submission_id) {
            Some(id) => DraftEntry::update_or_create(DraftEntry::id.eq(id), values).await?,
            None => values.await?,
        };

        save_change::<Entry>(
            &submission,
            existing,
            id,
            SubmissionChange::create()
                .theme_id(input.theme_id)
                .theme_submission_id(input.theme_submission_id)
                .entry_submission_id(Some(draft.id)),
        )
        .await?;

        tx.commit().await?;

        Ok(draft.id)
    }

    async fn save_published(entry: Option<Entry>, input: SaveEntryInput, user: &User) -> Result<Entry, AppError> {
        user.authorize(EntryPolicy::create, ()).await?;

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
