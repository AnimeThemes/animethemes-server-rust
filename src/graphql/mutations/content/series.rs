use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::series::{SaveSeriesAction, SaveSeriesInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Series as SeriesModel;
use crate::policies::content::series::SeriesPolicy;

#[derive(Default)]
pub struct SeriesMutation;

#[Object]
impl SeriesMutation {
    async fn save_series(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveSeriesInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveSeriesAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_series(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let series = SeriesModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(SeriesPolicy::delete, &series)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveSeriesAction::delete(series, &user).await.extend()?;

        Ok(true)
    }
}
