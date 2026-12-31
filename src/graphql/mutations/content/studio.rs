use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::studio::{SaveStudioAction, SaveStudioInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Studio as StudioModel;
use crate::policies::content::studio::StudioPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct StudioMutation;

#[Object]
impl StudioMutation {
    #[graphql(visible = "is_development")]
    async fn save_studio(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveStudioInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveStudioAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_studio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let studio = StudioModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(StudioPolicy::delete, &studio).await?;

        SaveStudioAction::delete(studio, &user).await?;

        Ok(true)
    }
}
