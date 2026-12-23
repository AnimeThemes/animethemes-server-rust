use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;
use serde::Deserialize;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::models::auth::User;
use crate::models::content::{DraftSeries, Series, SubmissionChange};
use crate::policies::content::series::SeriesPolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveSeriesInput")]
pub struct SaveSeriesInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    pub title: Option<SeriesTitleInput>,

    #[validate(min_length(1), max_length(192))]
    pub slug: Option<String>,
}

#[derive(InputObject, Validate, Default, Deserialize)]
#[graphql(name = "SeriesTitleInput")]
pub struct SeriesTitleInput {
    #[validate(min_length(1), max_length(255))]
    pub romaji: Option<String>,
}

pub struct SaveSeriesAction;

impl SaveSeriesAction {
    pub async fn save(id: Option<u64>, mut input: SaveSeriesInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(input, user).await;
        }

        let model = match id {
            Some(id) => Some(Series::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<Series>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(input: SaveSeriesInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = find_change::<Series>(&submission, input.change_id).await?;

        let title = input.title.as_ref();

        let values = DraftSeries::create()
            .submission_id(submission.id)
            .when_some(title.and_then(|value| value.romaji.clone()), |b, v| b.title(Some(v)))
            .when_some(input.slug, |b, v| b.slug(Some(v)));

        let draft = match existing.as_ref().and_then(|change| change.series_submission_id) {
            Some(id) => DraftSeries::update_or_create(DraftSeries::id.eq(id), values).await?,
            None => values.await?,
        };

        save_change::<Series>(
            &submission,
            existing,
            input.id,
            SubmissionChange::create().series_submission_id(Some(draft.id)),
        )
        .await?;

        tx.commit().await?;

        Ok(draft.id)
    }

    async fn save_published(series: Option<Series>, input: SaveSeriesInput, user: &User) -> Result<Series, AppError> {
        user.authorize(SeriesPolicy::create, ()).await?;

        let title = input.title.as_ref();

        let values = Series::create()
            .when_some(title.and_then(|n| n.romaji.as_deref()), |b, v| b.title(v))
            .when_some(input.slug, |b, v| b.slug(v));

        let series = match series {
            Some(series) => Series::update_or_create(Series::id.eq(series.id), values).await?,
            None => values.await?,
        };

        Ok(series)
    }

    pub async fn delete(series: Series, _user: &User) -> Result<(), AppError> {
        series.delete().await?;

        Ok(())
    }
}
