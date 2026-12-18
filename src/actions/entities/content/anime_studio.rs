use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{check_anime, comparison, submission};
use crate::models::auth::User;
use crate::models::content::{
    AnimeStudio, SubmissionAnimeComparison, SubmissionAnimeComparisonType, SubmissionAnimeEdge,
};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeStudioInput")]
pub struct SaveAnimeStudioInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub anime_id: Option<u64>,

    pub studio_id: Option<u64>,
    pub studio_submission_id: Option<u64>,
}

pub struct SaveAnimeStudioAction;

impl SaveAnimeStudioAction {
    pub async fn save(id: Option<u64>, input: SaveAnimeStudioInput, user: &User) -> Result<u64, AppError> {
        if input.submission_id.is_some() || !user.is_moderator() {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(AnimeStudio::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(id: Option<u64>, input: SaveAnimeStudioInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        check_anime(&submission, input.anime_id)?;

        let current = match id {
            Some(id) => Some(AnimeStudio::find_or_fail(id).await?),
            None => None,
        };

        if let Some(current) = &current {
            check_anime(&submission, Some(current.anime_id))?;
        }

        let target_id = if input.studio_submission_id.is_some() {
            None
        } else {
            input.studio_id.or_else(|| current.as_ref().map(|row| row.studio_id))
        };

        if target_id.is_none() && input.studio_submission_id.is_none() {
            return Err(AppError::ForbiddenWithMessage("A studio is required.".into()));
        }

        let edge = comparison(
            &submission,
            SubmissionAnimeComparisonType::AnimeStudio,
            SubmissionAnimeComparison::create().anime_studio_id(id),
            SubmissionAnimeEdge::create()
                .studio_id(target_id)
                .studio_submission_id(input.studio_submission_id),
        )
        .await?;

        tx.commit().await?;

        Ok(edge.id)
    }

    async fn save_published(
        animestudio: Option<AnimeStudio>,
        mut input: SaveAnimeStudioInput,
        _user: &User,
    ) -> Result<AnimeStudio, AppError> {
        input.id = animestudio.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = AnimeStudio::create()
            .when_some(input.anime_id, |b, v| b.anime_id(v))
            .when_some(input.studio_id, |b, v| b.studio_id(v));

        let model = match animestudio {
            Some(animestudio) => AnimeStudio::update_or_create(AnimeStudio::id.eq(animestudio.id), values).await?,
            None => values.await?,
        };

        Ok(model)
    }

    pub async fn delete(animestudio: AnimeStudio, _user: &User) -> Result<(), AppError> {
        animestudio.delete().await?;

        Ok(())
    }
}
