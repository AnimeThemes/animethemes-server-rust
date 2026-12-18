use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::entry::{SaveEntryAction, SaveEntryInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Entry as EntryModel;
use crate::policies::content::entry::EntryPolicy;

#[derive(Default)]
pub struct EntryMutation;

#[Object]
impl EntryMutation {
    async fn save_entry(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveEntryInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveEntryAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_entry(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let entry = EntryModel::query().find(id).await?.ok_or(AppError::NotFound).extend()?;

        user.authorize(EntryPolicy::delete, &entry)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveEntryAction::delete(entry, &user).await.extend()?;

        Ok(true)
    }
}
