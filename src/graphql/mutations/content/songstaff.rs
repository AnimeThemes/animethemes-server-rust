use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::songstaff::{SaveSongStaffAction, SaveSongStaffInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::SongStaff as SongStaffModel;
use crate::policies::content::songstaff::SongStaffPolicy;

#[derive(Default)]
pub struct SongStaffMutation;

#[Object]
impl SongStaffMutation {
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
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveSongStaffAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_song_staff(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let staff = SongStaffModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(SongStaffPolicy::delete, &staff)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveSongStaffAction::delete(staff, &user).await.extend()?;

        Ok(true)
    }
}
