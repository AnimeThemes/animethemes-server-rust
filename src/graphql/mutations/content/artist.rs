use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::artist::{SaveArtistAction, SaveArtistInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Artist as ArtistModel;
use crate::policies::content::artist::ArtistPolicy;

#[derive(Default)]
pub struct ArtistMutation;

#[Object]
impl ArtistMutation {
    async fn save_artist(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveArtistInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveArtistAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_artist(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let artist = ArtistModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(ArtistPolicy::delete, &artist)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveArtistAction::delete(artist, &user).await.extend()?;

        Ok(true)
    }
}
