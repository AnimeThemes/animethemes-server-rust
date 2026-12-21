use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::anime_studio::{SaveAnimeStudioAction, SaveAnimeStudioInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::AnimeStudio as AnimeStudioModel;
use crate::policies::content::anime::AnimePolicy;

#[derive(Default)]
pub struct AnimeStudioMutation;

#[Object]
impl AnimeStudioMutation {
    async fn save_anime_studio(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveAnimeStudioInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveAnimeStudioAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_anime_studio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let animestudio = AnimeStudioModel::query()
            .with((AnimeStudioModel::anime, AnimeStudioModel::studio))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(AnimePolicy::detach_studio, (&animestudio.anime, &animestudio.studio))
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveAnimeStudioAction::delete(animestudio, &user).await.extend()?;

        Ok(true)
    }
}
