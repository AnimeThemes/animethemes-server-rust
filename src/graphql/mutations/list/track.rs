use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};
use laravel::feature;

use crate::actions::entities::list::track::delete_track::DeleteTrackAction;
use crate::actions::entities::list::track::insert_track::{InsertTrackAction, InsertTrackActionParameters};
use crate::actions::entities::list::track::update_track::{UpdateTrackAction, UpdateTrackActionParameters};
use crate::graphql::types::list::track::PlaylistTrack;
use crate::models::auth::User;
use crate::models::list::{Playlist as PlaylistModel, Track};
use crate::policies::list::track::PlaylistTrackPolicy;
use crate::{AppError, features};

#[derive(Default)]
pub struct PlaylistTrackMutation;

#[Object]
impl PlaylistTrackMutation {
    async fn create_playlist_track(
        &self,
        ctx: &Context<'_>,
        playlist: String,
        input: InsertTrackActionParameters,
    ) -> Result<PlaylistTrack> {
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
            .filter(PlaylistModel::hashid.eq(playlist))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(PlaylistTrackPolicy::create, &playlist)
            .await
            .map_err(AppError::from)
            .extend()?;

        let track = InsertTrackAction::insert(playlist, input, &user).await.extend()?;

        Ok(track.into())
    }

    async fn update_playlist_track(
        &self,
        ctx: &Context<'_>,
        id: String,
        playlist: String,
        input: UpdateTrackActionParameters,
    ) -> Result<PlaylistTrack> {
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
            .filter(PlaylistModel::hashid.eq(playlist))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(PlaylistTrackPolicy::update, &playlist)
            .await
            .map_err(AppError::from)
            .extend()?;

        let track = Track::query()
            .filter(Track::hashid.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        let track = UpdateTrackAction::update(track, input).await.extend()?;

        Ok(track.into())
    }

    async fn delete_playlist_track(&self, ctx: &Context<'_>, id: String, playlist: String) -> Result<bool> {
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
            .filter(PlaylistModel::hashid.eq(playlist))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(PlaylistTrackPolicy::delete, &playlist)
            .await
            .map_err(AppError::from)
            .extend()?;

        let track = Track::query()
            .filter(Track::hashid.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        DeleteTrackAction::delete(track).await.extend()?;

        Ok(true)
    }
}
