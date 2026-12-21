use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::anime_series::{SaveAnimeSeriesAction, SaveAnimeSeriesInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::AnimeSeries as AnimeSeriesModel;
use crate::policies::content::anime::AnimePolicy;

#[derive(Default)]
pub struct AnimeSeriesMutation;

#[Object]
impl AnimeSeriesMutation {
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
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveAnimeSeriesAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_anime_series(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let animeseries = AnimeSeriesModel::query()
            .with((AnimeSeriesModel::anime, AnimeSeriesModel::series))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(AnimePolicy::detach_series, (&animeseries.anime, &animeseries.series))
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveAnimeSeriesAction::delete(animeseries, &user).await.extend()?;

        Ok(true)
    }
}
