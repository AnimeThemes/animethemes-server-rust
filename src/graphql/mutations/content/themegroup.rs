use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::content::themegroup::{SaveThemeGroupAction, SaveThemeGroupInput};
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::ThemeGroup as ThemeGroupModel;
use crate::policies::content::themegroup::ThemeGroupPolicy;

#[derive(Default)]
pub struct ThemeGroupMutation;

#[Object]
impl ThemeGroupMutation {
    async fn save_theme_group(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveThemeGroupInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let id = SaveThemeGroupAction::save(id, input, &user).await.extend()?;

        Ok(SavedContent { id })
    }

    async fn delete_theme_group(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let group = ThemeGroupModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(ThemeGroupPolicy::delete, &group)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveThemeGroupAction::delete(group, &user).await.extend()?;

        Ok(true)
    }
}
