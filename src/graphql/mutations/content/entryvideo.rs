use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::entry_video::{EntryVideoInput, SaveEntryVideoAction};
use crate::graphql::is_development;
use crate::models::auth::User;
use crate::models::content::EntryVideo;
use crate::policies::content::entry::EntryPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct EntryVideoMutation;

#[Object]
impl EntryVideoMutation {
    #[graphql(visible = "is_development")]
    async fn save_entry_video(&self, ctx: &Context<'_>, id: Option<u64>, input: EntryVideoInput) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        user.authorize(EntryPolicy::attach_video, ()).await?;

        SaveEntryVideoAction::save(id, input, &user).await?;

        Ok(true)
    }

    #[graphql(visible = "is_development")]
    async fn delete_entry_video(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let pivot = EntryVideo::query()
            .with((EntryVideo::entry, EntryVideo::video))
            .find(id)
            .await?
            .ok_or(AppError::NotFound)?;

        user.authorize(EntryPolicy::detach_video, &pivot).await?;

        SaveEntryVideoAction::delete(pivot, &user).await?;

        Ok(true)
    }
}
