use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::artist_member::{SaveArtistMemberAction, SaveArtistMemberInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::ArtistMember as ArtistMemberModel;
use crate::policies::content::artist::ArtistPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct ArtistMemberMutation;

#[Object]
impl ArtistMemberMutation {
    #[graphql(visible = "is_development")]
    async fn save_artist_member(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveArtistMemberInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveArtistMemberAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_artist_member(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let artistmember = ArtistMemberModel::query()
            .with((ArtistMemberModel::artist, ArtistMemberModel::member))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)?;

        user.authorize(
            ArtistPolicy::detach_member,
            (&artistmember.artist, &artistmember.member),
        )
        .await?;

        SaveArtistMemberAction::delete(artistmember, &user).await?;

        Ok(true)
    }
}
