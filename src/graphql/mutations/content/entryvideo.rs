use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::entry_video::{EntryVideoInput, SaveEntryVideoAction};
use crate::models::auth::User;
use crate::models::content::EntryVideo;
use crate::policies::content::entry::EntryPolicy;

#[derive(Default)]
pub struct EntryVideoMutation;

#[Object]
impl EntryVideoMutation {
    async fn save_entry_video(&self, ctx: &Context<'_>, id: Option<u64>, input: EntryVideoInput) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        user.authorize(EntryPolicy::attach_video, ())
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveEntryVideoAction::save(id, input, &user).await.extend()?;

        Ok(true)
    }

    async fn delete_entry_video(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let pivot = EntryVideo::query()
            .with((EntryVideo::entry, EntryVideo::video))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(EntryPolicy::detach_video, &pivot)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveEntryVideoAction::delete(pivot, &user).await.extend()?;

        Ok(true)
    }
}
