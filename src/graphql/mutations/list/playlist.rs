use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};
use laravel::feature;

use crate::actions::entities::list::playlist::create_playlist::{CreatePlaylistAction, CreatePlaylistActionParameters};
use crate::actions::entities::list::playlist::delete_playlist::DeletePlaylistAction;
use crate::actions::entities::list::playlist::update_playlist::{UpdatePlaylistAction, UpdatePlaylistActionParameters};
use crate::graphql::types::list::playlist::Playlist;
use crate::models::auth::User;
use crate::models::list::Playlist as PlaylistModel;
use crate::policies::list::playlist::PlaylistPolicy;
use crate::{AppError, features};

#[derive(Default)]
pub struct PlaylistMutation;

#[Object]
impl PlaylistMutation {
    async fn create_playlist(&self, ctx: &Context<'_>, input: CreatePlaylistActionParameters) -> Result<Playlist> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        if !feature::active(features::allow_playlist_management).await? {
            return Err(AppError::ForbiddenWithMessage("Feature disabled".to_string())).extend()?;
        }

        user.authorize(PlaylistPolicy::create, ())
            .await
            .map_err(AppError::from)
            .extend()?;

        let playlist = CreatePlaylistAction::create(
            CreatePlaylistActionParameters {
                user_id: user.id,
                ..input
            },
            &user,
        )
        .await
        .extend()?;

        Ok(playlist.into())
    }

    async fn update_playlist(
        &self,
        ctx: &Context<'_>,
        id: String,
        input: UpdatePlaylistActionParameters,
    ) -> Result<Playlist> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        if !feature::active(features::allow_playlist_management).await? {
            return Err(AppError::ForbiddenWithMessage("Feature disabled".to_string())).extend()?;
        }

        let playlist = PlaylistModel::query()
            .filter(PlaylistModel::hashid.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(PlaylistPolicy::update, &playlist)
            .await
            .map_err(AppError::from)
            .extend()?;

        let playlist = UpdatePlaylistAction::update(playlist, input, &user).await.extend()?;

        Ok(playlist.into())
    }

    async fn delete_playlist(&self, ctx: &Context<'_>, id: String) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        if !feature::active(features::allow_playlist_management).await? {
            return Err(AppError::ForbiddenWithMessage("Feature disabled".to_string())).extend()?;
        }

        let playlist = PlaylistModel::query()
            .filter(PlaylistModel::hashid.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(PlaylistPolicy::delete, &playlist)
            .await
            .map_err(AppError::from)
            .extend()?;

        let result = DeletePlaylistAction::delete(playlist, &user).await.extend()?;

        Ok(result)
    }
}
