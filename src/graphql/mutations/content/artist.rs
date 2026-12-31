use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::artist::{SaveArtistAction, SaveArtistInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Artist as ArtistModel;
use crate::policies::content::artist::ArtistPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct ArtistMutation;

#[Object]
impl ArtistMutation {
    #[graphql(visible = "is_development")]
    async fn save_artist(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveArtistInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveArtistAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_artist(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let artist = ArtistModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(ArtistPolicy::delete, &artist).await?;

        SaveArtistAction::delete(artist, &user).await?;

        Ok(true)
    }
}
