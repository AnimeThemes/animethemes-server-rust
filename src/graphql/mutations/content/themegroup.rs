use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::themegroup::{SaveThemeGroupAction, SaveThemeGroupInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::ThemeGroup as ThemeGroupModel;
use crate::policies::content::themegroup::ThemeGroupPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct ThemeGroupMutation;

#[Object]
impl ThemeGroupMutation {
    #[graphql(visible = "is_development")]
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
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveThemeGroupAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_theme_group(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let group = ThemeGroupModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(ThemeGroupPolicy::delete, &group).await?;

        SaveThemeGroupAction::delete(group, &user).await?;

        Ok(true)
    }
}
