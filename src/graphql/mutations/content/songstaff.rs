use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::songstaff::{SaveSongStaffAction, SaveSongStaffInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::SongStaff as SongStaffModel;
use crate::policies::content::songstaff::SongStaffPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct SongStaffMutation;

#[Object]
impl SongStaffMutation {
    #[graphql(visible = "is_development")]
    async fn save_song_staff(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveSongStaffInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveSongStaffAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_song_staff(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let staff = SongStaffModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(SongStaffPolicy::delete, &staff).await?;

        SaveSongStaffAction::delete(staff, &user).await?;

        Ok(true)
    }
}
