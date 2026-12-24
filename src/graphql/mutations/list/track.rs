use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};
use laravel::feature;

use crate::actions::entities::list::track::delete_track::DeleteTrackAction;
use crate::actions::entities::list::track::insert_track::{InsertTrackAction, InsertTrackActionParameters};
use crate::actions::entities::list::track::update_track::{UpdateTrackAction, UpdateTrackActionParameters};
use crate::graphql::types::list::track::PlaylistTrack;
use crate::models::auth::User;
use crate::models::list::{Playlist as PlaylistModel, Track};
use crate::policies::list::track::PlaylistTrackPolicy;
use crate::{AppError, Result, features};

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
            .ok_or(AppError::Unauthenticated)?;

        if !feature::active(features::allow_playlist_management).await? {
            return Err(AppError::ForbiddenWithMessage("Feature disabled".to_string()));
        }

        let playlist = PlaylistModel::query()
            .filter(PlaylistModel::hashid.eq(playlist))
            .first()
            .await?
            .ok_or(AppError::NotFound)?;

        user.authorize(PlaylistTrackPolicy::create, &playlist).await?;

        let track = InsertTrackAction::insert(playlist, input, &user).await?;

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
            .ok_or(AppError::Unauthenticated)?;

        if !feature::active(features::allow_playlist_management).await? {
            return Err(AppError::ForbiddenWithMessage("Feature disabled".to_string()));
        }

        let playlist = PlaylistModel::query()
            .filter(PlaylistModel::hashid.eq(playlist))
            .first()
            .await?
            .ok_or(AppError::NotFound)?;

        user.authorize(PlaylistTrackPolicy::update, &playlist).await?;

        let track = Track::query()
            .filter(Track::hashid.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)?;

        let track = UpdateTrackAction::update(track, input).await?;

        Ok(track.into())
    }

    async fn delete_playlist_track(&self, ctx: &Context<'_>, id: String, playlist: String) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        if !feature::active(features::allow_playlist_management).await? {
            return Err(AppError::ForbiddenWithMessage("Feature disabled".to_string()));
        }

        let playlist = PlaylistModel::query()
            .filter(PlaylistModel::hashid.eq(playlist))
            .first()
            .await?
            .ok_or(AppError::NotFound)?;

        user.authorize(PlaylistTrackPolicy::delete, &playlist).await?;

        let track = Track::query()
            .filter(Track::hashid.eq(id))
            .first()
            .await?
            .ok_or(AppError::NotFound)?;

        DeleteTrackAction::delete(track).await?;

        Ok(true)
    }
}
