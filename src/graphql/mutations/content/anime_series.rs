use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::anime_series::{SaveAnimeSeriesAction, SaveAnimeSeriesInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::AnimeSeries as AnimeSeriesModel;
use crate::policies::content::anime::AnimePolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct AnimeSeriesMutation;

#[Object]
impl AnimeSeriesMutation {
    #[graphql(visible = "is_development")]
    async fn save_anime_series(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveAnimeSeriesInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveAnimeSeriesAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_anime_series(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let animeseries = AnimeSeriesModel::query()
            .with((AnimeSeriesModel::anime, AnimeSeriesModel::series))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)?;

        user.authorize(AnimePolicy::detach_series, (&animeseries.anime, &animeseries.series))
            .await?;

        SaveAnimeSeriesAction::delete(animeseries, &user).await?;

        Ok(true)
    }
}
