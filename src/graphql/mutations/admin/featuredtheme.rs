use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::admin::featured_theme::{SaveFeaturedThemeAction, SaveFeaturedThemeInput};
use crate::graphql::types::admin::featuredtheme::FeaturedTheme;
use crate::models::admin::FeaturedTheme as FeaturedThemeModel;
use crate::models::auth::User;
use crate::policies::admin::featuredtheme::FeaturedThemePolicy;

#[derive(Default)]
pub struct FeaturedThemeMutation;

#[Object]
impl FeaturedThemeMutation {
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
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(
                FeaturedThemeModel::query()
                    .find(id)
                    .await?
                    .ok_or(AppError::NotFound)
                    .extend()?,
            )
        } else {
            None
        };

        if let Some(featuredtheme) = &model {
            user.authorize(FeaturedThemePolicy::update, &featuredtheme)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(FeaturedThemePolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let featuredtheme = SaveFeaturedThemeAction::save(model, input, &user).await.extend()?;

        Ok(featuredtheme.into())
    }

    async fn delete_featured_theme(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let featuredtheme = FeaturedThemeModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(FeaturedThemePolicy::delete, &featuredtheme)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveFeaturedThemeAction::delete(featuredtheme, &user).await.extend()?;

        Ok(true)
    }
}
