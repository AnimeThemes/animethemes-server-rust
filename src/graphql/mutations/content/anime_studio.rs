use async_graphql::{Context, Error, Object, Result, ResultExt};
use loco_rs::app::AppContext;
use sea_orm::{DatabaseConnection, EntityTrait};

use crate::AppError;
use crate::actions::entities::content::anime_studio::{
    SaveAnimeStudioAction, SaveAnimeStudioInput,
};
use crate::entities::content::anime_studios;
use crate::graphql::types::content::anime_studios::AnimeStudio;
use crate::middlewares::current_user::CurrentUser;
use crate::policies::content::anime_studios::AnimeStudioPolicy;
use crate::policies::{Policy, PolicyAction};

#[derive(Default)]
pub struct AnimeStudioMutation;

#[Object]
impl AnimeStudioMutation {
    async fn save_anime_studio(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveAnimeStudioInput,
    ) -> Result<AnimeStudio> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let model = if let Some(id) = id {
            Some(
                anime_studios::Entity::find_by_id(id)
                    .one(db)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(animestudio) = &model {
            AnimeStudioPolicy::check(Some(user), PolicyAction::Update, Some(animestudio))
                .authorize()
                .extend()?;
        } else {
            AnimeStudioPolicy::check(Some(user), PolicyAction::Create, None)
                .authorize()
                .extend()?;
        }

        let animestudio =
            SaveAnimeStudioAction::save(ctx.data_unchecked::<AppContext>(), model, input, &user)
                .await
                .extend()?;

        Ok(animestudio.into())
    }

    async fn delete_anime_studio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let animestudio = anime_studios::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        AnimeStudioPolicy::check(Some(user), PolicyAction::Delete, Some(&animestudio))
            .authorize()
            .extend()?;

        SaveAnimeStudioAction::delete(ctx.data_unchecked::<AppContext>(), animestudio, &user)
            .await
            .extend()?;

        Ok(true)
    }
}
