use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::entry::{SaveEntryAction, SaveEntryInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Entry as EntryModel;
use crate::policies::content::entry::EntryPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct EntryMutation;

#[Object]
impl EntryMutation {
    #[graphql(visible = "is_development")]
    async fn save_entry(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveEntryInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveEntryAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_entry(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let entry = EntryModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(EntryPolicy::delete, &entry).await?;

        SaveEntryAction::delete(entry, &user).await?;

        Ok(true)
    }
}
