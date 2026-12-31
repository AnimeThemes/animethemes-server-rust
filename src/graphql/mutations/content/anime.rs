use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::anime::{SaveAnimeAction, SaveAnimeInput};
use crate::actions::entities::content::backfill_anime::{BackfillAnimeAction, BackfillAnimeResult};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Anime as AnimeModel;
use crate::policies::content::anime::AnimePolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct AnimeMutation;

#[Object]
impl AnimeMutation {
    #[graphql(visible = "is_development")]
    async fn backfill_anime(&self, ctx: &Context<'_>, id: u64) -> Result<BackfillAnimeResult> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        user.authorize(AnimePolicy::create, ()).await?;

        BackfillAnimeAction::run(id).await
    }

    #[graphql(visible = "is_development")]
    async fn save_anime(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveAnimeInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveAnimeAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_anime(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let anime = AnimeModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(AnimePolicy::delete, &anime).await?;

        SaveAnimeAction::delete(anime, &user).await?;

        Ok(true)
    }
}
