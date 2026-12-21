use async_graphql::InputObject;
use laravel::db;
use laravel::model::create;
use laravel::validation::Validate;

use crate::AppError;
use crate::config::playlists::PlaylistsConfig;
use crate::models::SortableExt;
use crate::models::auth::{Roles, User};
use crate::models::content::{Entry, Video};
use crate::models::list::{Playlist, Track};
use crate::policies::has_any_role;

#[derive(InputObject, Validate)]
#[graphql(name = "CreatePlaylistTrackInput")]
pub struct InsertTrackActionParameters {
    #[validate(exists(Entry::id))]
    pub entry_id: u64,

    #[validate(exists(Video::id))]
    pub video_id: u64,

    #[validate(min_value(1))]
    pub position: Option<i64>,
}

pub struct InsertTrackAction {}

impl InsertTrackAction {
    pub async fn insert(
        playlist: Playlist,
        input: InsertTrackActionParameters,
        user: &User,
    ) -> Result<Track, AppError> {
        input.validate().await?;

        let count = Track::query()
            .filter(Track::playlist_id.eq(playlist.id))
            .count()
            .await?;

        let config = laravel::config();
        let config = config.section::<PlaylistsConfig>();

        let max_tracks = config.playlist_max_tracks;

        if count >= max_tracks && !has_any_role(&user.roles, &[Roles::Admin, Roles::Patron]) {
            return Err(AppError::ForbiddenWithMessage(
                "This playlist has reached the maximum number of tracks".to_string(),
            ));
        }

        let transaction = db::begin().await?;

        let mut track = create!(Track {
            playlist_id: playlist.id,
            entry_id: Some(input.entry_id),
            video_id: Some(input.video_id),
        })
        .await?;

        if let Some(position) = input.position {
            track = track.move_to(position).await?;
        }

        track.refresh().await?;

        transaction.commit().await?;

        Ok(track)
    }
}
