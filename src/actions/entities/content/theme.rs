use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{check_anime, comparison, submission};
use crate::enums::content::ThemeType;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{
    DraftTheme, SubmissionAnimeComparison, SubmissionAnimeComparisonType, SubmissionAnimeEdge, Theme,
};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveThemeInput")]
pub struct SaveThemeInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub anime_id: Option<u64>,

    pub submission_id: Option<u64>,

    pub r#type: Option<ThemeType>,

    #[validate(min_value(1), max_value(99))]
    pub sequence: Sometimes<Option<i32>>,

    pub slug: Option<String>,

    pub group_id: Sometimes<Option<u64>>,
    pub group_submission_id: Option<u64>,

    pub song_id: Sometimes<Option<u64>>,
    pub song_submission_id: Option<u64>,
}

pub struct SaveThemeAction;

impl SaveThemeAction {
    pub async fn save(id: Option<u64>, input: SaveThemeInput, user: &User) -> Result<u64, AppError> {
        if input.submission_id.is_some() || !user.is_moderator() {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(Theme::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(id: Option<u64>, input: SaveThemeInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        check_anime(&submission, input.anime_id)?;

        if let Some(id) = id {
            let theme = Theme::find_or_fail(id).await?;
            check_anime(&submission, Some(theme.anime_id))?;
        }

        let draft = DraftTheme::create()
            .slug(input.slug)
            .r#type(input.r#type)
            .when_defined(input.sequence, |b, v| b.sequence(v))
            .await?;

        comparison(
            &submission,
            SubmissionAnimeComparisonType::Theme,
            SubmissionAnimeComparison::create().theme_id(id),
            SubmissionAnimeEdge::create()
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

    async fn save_published(theme: Option<Theme>, mut input: SaveThemeInput, _user: &User) -> Result<Theme, AppError> {
        input.id = theme.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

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
