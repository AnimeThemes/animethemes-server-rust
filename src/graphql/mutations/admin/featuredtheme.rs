use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::admin::featured_theme::{SaveFeaturedThemeAction, SaveFeaturedThemeInput};
use crate::graphql::is_development;
use crate::graphql::types::admin::featuredtheme::FeaturedTheme;
use crate::models::admin::FeaturedTheme as FeaturedThemeModel;
use crate::models::auth::User;
use crate::policies::admin::featuredtheme::FeaturedThemePolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct FeaturedThemeMutation;

#[Object]
impl FeaturedThemeMutation {
    #[graphql(visible = "is_development")]
    async fn save_featured_theme(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveFeaturedThemeInput,
    ) -> Result<FeaturedTheme> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let model = if let Some(id) = id {
            Some(FeaturedThemeModel::query().find(id).await?.ok_or(AppError::NotFound)?)
        } else {
            None
        };

        if let Some(featuredtheme) = &model {
            user.authorize(FeaturedThemePolicy::update, &featuredtheme).await?;
        } else {
            user.authorize(FeaturedThemePolicy::create, ()).await?;
        }

        let featuredtheme = SaveFeaturedThemeAction::save(model, input, &user).await?;

        Ok(featuredtheme.into())
    }

    #[graphql(visible = "is_development")]
    async fn delete_featured_theme(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let featuredtheme = FeaturedThemeModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(FeaturedThemePolicy::delete, &featuredtheme).await?;

        SaveFeaturedThemeAction::delete(featuredtheme, &user).await?;

        Ok(true)
    }
}
