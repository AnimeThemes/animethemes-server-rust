use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::user::favorite::{
    FavoriteAction, FavoriteableType, ToggleFavoriteActionParameters, UpdateFavoriteActionParameters,
};
use crate::graphql::types::user::favorite::Favorite;
use crate::models::auth::User;
use crate::models::user::Favorite as FavoriteModel;
use crate::policies::user::favorite::FavoritePolicy;

#[derive(Default)]
pub struct FavoriteMutation;

#[Object]
impl FavoriteMutation {
    async fn toggle_favorite(
        &self,
        ctx: &Context<'_>,
        #[graphql(name = "favorite")] favoriteable: FavoriteableType,
    ) -> Result<Option<Favorite>> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        user.authorize(FavoritePolicy::create, ())
            .await
            .map_err(AppError::from)
            .extend()?;

        let model = FavoriteAction::toggle(ToggleFavoriteActionParameters {
            favoriteable: favoriteable,
            user_id: user.id,
        })
        .await
        .extend()?;

        Ok(model.map(Into::into))
    }

    async fn update_favorite(
        &self,
        ctx: &Context<'_>,
        id: u64,
        input: UpdateFavoriteActionParameters,
    ) -> Result<Favorite> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let favorite = FavoriteModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(FavoritePolicy::update, &favorite)
            .await
            .map_err(AppError::from)
            .extend()?;

        let model = FavoriteAction::update_favorite(favorite, input).await.extend()?;

        Ok(model.into())
    }
}
