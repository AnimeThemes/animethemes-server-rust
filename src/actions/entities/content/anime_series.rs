use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::models::auth::User;
use crate::models::content::{AnimeSeries, DraftSeries, Series, SubmissionChange};
use crate::policies::content::anime::AnimePolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeSeriesInput")]
pub struct SaveAnimeSeriesInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    pub anime_id: Option<u64>,

    #[validate(exists(Series::id))]
    pub series_id: Option<u64>,

    #[validate(exists(DraftSeries::id))]
    pub series_submission_id: Option<u64>,
}

pub struct SaveAnimeSeriesAction;

impl SaveAnimeSeriesAction {
    pub async fn save(id: Option<u64>, mut input: SaveAnimeSeriesInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(AnimeSeries::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<AnimeSeries>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(id: Option<u64>, input: SaveAnimeSeriesInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = find_change::<AnimeSeries>(&submission, input.change_id).await?;

        let edge = save_change::<AnimeSeries>(
            &submission,
            existing,
            id,
            SubmissionChange::create()
                .series_id(input.series_id)
                .series_submission_id(input.series_submission_id),
        )
        .await?;

        tx.commit().await?;

        Ok(edge.id)
    }

    async fn save_published(
        animeseries: Option<AnimeSeries>,
        input: SaveAnimeSeriesInput,
        user: &User,
    ) -> Result<AnimeSeries, AppError> {
        user.authorize(AnimePolicy::attach_series, ()).await?;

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
