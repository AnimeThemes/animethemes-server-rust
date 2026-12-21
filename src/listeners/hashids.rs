use laravel::event::{Event, listener};
use laravel::model::Created;

use crate::models::HasHashId;
use crate::models::list::{Playlist, Track};

#[listener(at_dispatch)]
pub async fn playlist_hashid(event: Event<Created<Playlist>>) -> laravel::Result<()> {
    event.model.update_hashid().await?;

    Ok(())
}

#[listener(at_dispatch)]
pub async fn track_hashid(event: Event<Created<Track>>) -> laravel::Result<()> {
    event.model.update_hashid().await?;

    Ok(())
}
