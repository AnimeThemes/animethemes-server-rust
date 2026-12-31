use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::series::{SaveSeriesAction, SaveSeriesInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Series as SeriesModel;
use crate::policies::content::series::SeriesPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct SeriesMutation;

#[Object]
impl SeriesMutation {
    #[graphql(visible = "is_development")]
    async fn save_series(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveSeriesInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveSeriesAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_series(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let series = SeriesModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(SeriesPolicy::delete, &series).await?;

        SaveSeriesAction::delete(series, &user).await?;

        Ok(true)
    }
}
