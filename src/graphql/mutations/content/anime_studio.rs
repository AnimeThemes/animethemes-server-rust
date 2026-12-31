use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::anime_studio::{SaveAnimeStudioAction, SaveAnimeStudioInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::AnimeStudio as AnimeStudioModel;
use crate::policies::content::anime::AnimePolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct AnimeStudioMutation;

#[Object]
impl AnimeStudioMutation {
    #[graphql(visible = "is_development")]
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
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveAnimeStudioAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_anime_studio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let animestudio = AnimeStudioModel::query()
            .with((AnimeStudioModel::anime, AnimeStudioModel::studio))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)?;

        user.authorize(AnimePolicy::detach_studio, (&animestudio.anime, &animestudio.studio))
            .await?;

        SaveAnimeStudioAction::delete(animestudio, &user).await?;

        Ok(true)
    }
}
