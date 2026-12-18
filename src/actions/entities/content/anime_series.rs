use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{check_anime, comparison, submission};
use crate::models::auth::User;
use crate::models::content::{
    AnimeSeries, SubmissionAnimeComparison, SubmissionAnimeComparisonType, SubmissionAnimeEdge,
};

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeSeriesInput")]
pub struct SaveAnimeSeriesInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub anime_id: Option<u64>,

    pub series_id: Option<u64>,
    pub series_submission_id: Option<u64>,
}

pub struct SaveAnimeSeriesAction;

impl SaveAnimeSeriesAction {
    pub async fn save(id: Option<u64>, input: SaveAnimeSeriesInput, user: &User) -> Result<u64, AppError> {
        if input.submission_id.is_some() || !user.is_moderator() {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(AnimeSeries::find_or_fail(id).await?),
            None => None,
        };

        Ok(Self::save_published(model, input, user).await?.id)
    }

    async fn save_submission(id: Option<u64>, input: SaveAnimeSeriesInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        check_anime(&submission, input.anime_id)?;

        let current = match id {
            Some(id) => Some(AnimeSeries::find_or_fail(id).await?),
            None => None,
        };

        if let Some(current) = &current {
            check_anime(&submission, Some(current.anime_id))?;
        }

        let target_id = if input.series_submission_id.is_some() {
            None
        } else {
            input.series_id.or_else(|| current.as_ref().map(|row| row.series_id))
        };

        if target_id.is_none() && input.series_submission_id.is_none() {
            return Err(AppError::ForbiddenWithMessage("A series is required.".into()));
        }

        let edge = comparison(
            &submission,
            SubmissionAnimeComparisonType::AnimeSeries,
            SubmissionAnimeComparison::create().anime_series_id(id),
            SubmissionAnimeEdge::create()
                .series_id(target_id)
                .series_submission_id(input.series_submission_id),
        )
        .await?;

        tx.commit().await?;

        Ok(edge.id)
    }

    async fn save_published(
        animeseries: Option<AnimeSeries>,
        mut input: SaveAnimeSeriesInput,
        _user: &User,
    ) -> Result<AnimeSeries, AppError> {
        input.id = animeseries.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = AnimeSeries::create()
            .when_some(input.anime_id, |b, v| b.anime_id(v))
            .when_some(input.series_id, |b, v| b.series_id(v));

        let model = match animeseries {
            Some(animeseries) => AnimeSeries::update_or_create(AnimeSeries::id.eq(animeseries.id), values).await?,
            None => values.await?,
        };

        Ok(model)
    }

    pub async fn delete(animeseries: AnimeSeries, _user: &User) -> Result<(), AppError> {
        animeseries.delete().await?;

        Ok(())
    }
}
