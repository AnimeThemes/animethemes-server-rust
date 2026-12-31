use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::theme::{SaveThemeAction, SaveThemeInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::Theme as ThemeModel;
use crate::policies::content::theme::ThemePolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct ThemeMutation;

#[Object]
impl ThemeMutation {
    #[graphql(visible = "is_development")]
    async fn save_theme(&self, ctx: &Context<'_>, id: Option<u64>, input: SaveThemeInput) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveThemeAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_theme(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let theme = ThemeModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(ThemePolicy::delete, &theme).await?;

        SaveThemeAction::delete(theme, &user).await?;

        Ok(true)
    }
}
