use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::models::auth::User;
use crate::models::content::AnimeSeries;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnimeSeriesInput")]
pub struct SaveAnimeSeriesInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id))]
    pub anime_id: Option<u64>,

    pub submission_anime_id: Option<u64>,

    #[validate(required_without(id))]
    pub series_id: Option<u64>,

    pub submission_series_id: Option<u64>,
}

pub struct SaveAnimeSeriesAction;

impl SaveAnimeSeriesAction {
    pub async fn save(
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
