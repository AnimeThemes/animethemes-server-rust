use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::synonym::{SaveSynonymAction, SaveSynonymInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Synonym as SynonymModel;
use crate::policies::content::synonym::SynonymPolicy;

#[derive(Default)]
pub struct SynonymMutation;

#[Object]
impl SynonymMutation {
    async fn save_synonym(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveSynonymInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveSynonymAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_synonym(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let synonym = SynonymModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(SynonymPolicy::delete, &synonym)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveSynonymAction::delete(synonym, &user).await.extend()?;

        Ok(true)
    }
}
