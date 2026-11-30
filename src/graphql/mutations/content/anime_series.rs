use async_graphql::{Context, Error, Object, Result, ResultExt};
use loco_rs::app::AppContext;
use sea_orm::{DatabaseConnection, EntityTrait};

use crate::AppError;
use crate::actions::entities::content::anime_series::{
    SaveAnimeSeriesAction, SaveAnimeSeriesInput,
};
use crate::entities::content::anime_series;
use crate::graphql::types::content::anime_series::AnimeSeries;
use crate::middlewares::current_user::CurrentUser;
use crate::policies::content::anime_series::AnimeSeriesPolicy;
use crate::policies::{Policy, PolicyAction};

#[derive(Default)]
pub struct AnimeSeriesMutation;

#[Object]
impl AnimeSeriesMutation {
    async fn save_anime_series(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveAnimeSeriesInput,
    ) -> Result<AnimeSeries> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let model = if let Some(id) = id {
            Some(
                anime_series::Entity::find_by_id(id)
                    .one(db)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(animeseries) = &model {
            AnimeSeriesPolicy::check(Some(user), PolicyAction::Update, Some(animeseries))
                .authorize()
                .extend()?;
        } else {
            AnimeSeriesPolicy::check(Some(user), PolicyAction::Create, None)
                .authorize()
                .extend()?;
        }

        let animeseries =
            SaveAnimeSeriesAction::save(ctx.data_unchecked::<AppContext>(), model, input, &user)
                .await
                .extend()?;

        Ok(animeseries.into())
    }

    async fn delete_anime_series(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let animeseries = anime_series::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        AnimeSeriesPolicy::check(Some(user), PolicyAction::Delete, Some(&animeseries))
            .authorize()
            .extend()?;

        SaveAnimeSeriesAction::delete(ctx.data_unchecked::<AppContext>(), animeseries, &user)
            .await
            .extend()?;

        Ok(true)
    }
}
