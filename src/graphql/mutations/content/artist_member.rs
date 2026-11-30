use async_graphql::{Context, Error, Object, Result, ResultExt};
use loco_rs::app::AppContext;
use sea_orm::{DatabaseConnection, EntityTrait};

use crate::AppError;
use crate::actions::entities::content::artist_member::{
    SaveArtistMemberAction, SaveArtistMemberInput,
};
use crate::entities::content::artist_members;
use crate::graphql::types::content::artist_member::ArtistMember;
use crate::middlewares::current_user::CurrentUser;
use crate::policies::content::artist_member::ArtistMemberPolicy;
use crate::policies::{Policy, PolicyAction};

#[derive(Default)]
pub struct ArtistMemberMutation;

#[Object]
impl ArtistMemberMutation {
    async fn save_artist_member(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveArtistMemberInput,
    ) -> Result<ArtistMember> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let model = if let Some(id) = id {
            Some(
                artist_members::Entity::find_by_id(id)
                    .one(db)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(artistmember) = &model {
            ArtistMemberPolicy::check(Some(user), PolicyAction::Update, Some(artistmember))
                .authorize()
                .extend()?;
        } else {
            ArtistMemberPolicy::check(Some(user), PolicyAction::Create, None)
                .authorize()
                .extend()?;
        }

        let artistmember =
            SaveArtistMemberAction::save(ctx.data_unchecked::<AppContext>(), model, input, &user)
                .await
                .extend()?;

        Ok(artistmember.into())
    }

    async fn delete_artist_member(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let artistmember = artist_members::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        ArtistMemberPolicy::check(Some(user), PolicyAction::Delete, Some(&artistmember))
            .authorize()
            .extend()?;

        SaveArtistMemberAction::delete(ctx.data_unchecked::<AppContext>(), artistmember, &user)
            .await
            .extend()?;

        Ok(true)
    }
}
