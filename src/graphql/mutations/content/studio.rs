use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::studio::{SaveStudioAction, SaveStudioInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Studio as StudioModel;
use crate::policies::content::studio::StudioPolicy;

#[derive(Default)]
pub struct StudioMutation;

#[Object]
impl StudioMutation {
    async fn save_studio(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveStudioInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveStudioAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_studio(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let studio = StudioModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(StudioPolicy::delete, &studio)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveStudioAction::delete(studio, &user).await.extend()?;

        Ok(true)
    }
}
