use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::content::theme_staff::{SaveThemeStaffAction, SaveThemeStaffInput};
use crate::graphql::is_development;
use crate::graphql::types::content::SavedContent;
use crate::models::auth::User;
use crate::models::content::ThemeStaff as ThemeStaffModel;
use crate::policies::content::themestaff::ThemeStaffPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct ThemeStaffMutation;

#[Object]
impl ThemeStaffMutation {
    #[graphql(visible = "is_development")]
    async fn save_theme_staff(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveThemeStaffInput,
    ) -> Result<SavedContent> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let id = SaveThemeStaffAction::save(id, input, &user).await?;

        Ok(SavedContent { id })
    }

    #[graphql(visible = "is_development")]
    async fn delete_theme_staff(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let staff = ThemeStaffModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(ThemeStaffPolicy::delete, &staff).await?;

        SaveThemeStaffAction::delete(staff, &user).await?;

        Ok(true)
    }
}
