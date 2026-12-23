use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::enums::content::ThemeType;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{DraftSong, DraftTheme, DraftThemeGroup, Song, SubmissionChange, Theme, ThemeGroup};
use crate::policies::content::theme::ThemePolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveThemeInput")]
pub struct SaveThemeInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub anime_id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    pub r#type: Option<ThemeType>,

    #[validate(min_value(1), max_value(99))]
    pub sequence: Sometimes<Option<i32>>,

    pub slug: Option<String>,

    #[validate(exists(ThemeGroup::id))]
    pub group_id: Sometimes<Option<u64>>,

    #[validate(exists(DraftThemeGroup::id))]
    pub group_submission_id: Option<u64>,

    #[validate(exists(Song::id))]
    pub song_id: Sometimes<Option<u64>>,

    #[validate(exists(DraftSong::id))]
    pub song_submission_id: Option<u64>,
}

pub struct SaveThemeAction;

impl SaveThemeAction {
    pub async fn save(id: Option<u64>, mut input: SaveThemeInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(Theme::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<Theme>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(input: SaveThemeInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = find_change::<Theme>(&submission, input.change_id).await?;

        let values = DraftTheme::create()
            .submission_id(submission.id)
            .slug(input.slug)
            .r#type(input.r#type)
            .when_defined(input.sequence, |b, v| b.sequence(v));

        let draft = match existing.as_ref().and_then(|edge| edge.theme_submission_id) {
            Some(id) => DraftTheme::update_or_create(DraftTheme::id.eq(id), values).await?,
            None => values.await?,
        };

        save_change::<Theme>(
            &submission,
            existing,
            input.id,
            SubmissionChange::create()
                .theme_submission_id(Some(draft.id))
                .song_submission_id(input.song_submission_id)
                .group_submission_id(input.group_submission_id)
                .when_defined(input.song_id, |b, v| b.song_id(v))
                .when_defined(input.group_id, |b, v| b.group_id(v)),
        )
        .await?;

        tx.commit().await?;

        Ok(draft.id)
    }

    async fn save_published(theme: Option<Theme>, input: SaveThemeInput, user: &User) -> Result<Theme, AppError> {
        user.authorize(ThemePolicy::create, ()).await?;

        let values = Theme::create()
            .when_some(input.anime_id, |b, v| b.anime_id(v))
            .when_some(input.r#type, |b, v| b.r#type(v))
            .when_some(input.slug, |b, v| b.slug(v))
            .when_defined(input.sequence, |b, v| b.sequence(v))
            .when_defined(input.group_id, |b, v| b.group_id(v))
            .when_defined(input.song_id, |b, v| b.song_id(v));

        let theme = match theme {
            Some(theme) => Theme::update_or_create(Theme::id.eq(theme.id), values).await?,
            None => values.await?,
        };

        Ok(theme)
    }

    pub async fn delete(theme: Theme, _user: &User) -> Result<(), AppError> {
        theme.delete().await?;

        Ok(())
    }
}
