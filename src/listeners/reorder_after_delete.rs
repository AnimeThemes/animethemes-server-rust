use laravel::event::{Event, listener};
use laravel::model::Deleted;
use laravel_sortable::Sortable;

use crate::models::content::{Image, SongStaff};
use crate::models::list::Track;
use crate::models::user::Favorite;

#[listener]
pub async fn reorder_tracks(event: Event<Deleted<Track>>) -> laravel::Result<()> {
    event
        .model
        .sort_query()
        .filter(Track::position.gt(event.model.position))
        .decrement(Track::position, 1)
        .await?;

    Ok(())
}

#[listener]
pub async fn reorder_favorites(event: Event<Deleted<Favorite>>) -> laravel::Result<()> {
    event
        .model
        .sort_query()
        .filter(Favorite::position.gt(event.model.position))
        .decrement(Favorite::position, 1)
        .await?;

    Ok(())
}

#[listener]
pub async fn reorder_song_staff(event: Event<Deleted<SongStaff>>) -> laravel::Result<()> {
    event
        .model
        .sort_query()
        .filter(SongStaff::relevance.gt(event.model.relevance))
        .decrement(SongStaff::relevance, 1)
        .await?;

    Ok(())
}

#[listener]
pub async fn reorder_image(event: Event<Deleted<Image>>) -> laravel::Result<()> {
    event
        .model
        .sort_query()
        .filter(Image::imageable_type.is_not_null())
        .filter(Image::depth.gt(event.model.depth))
        .decrement(Image::depth, 1)
        .await?;

    Ok(())
}
