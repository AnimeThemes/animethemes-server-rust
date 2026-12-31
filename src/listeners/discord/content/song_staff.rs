use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::SongStaff;

#[listener]
pub async fn song_staff_created(event: Event<Created<SongStaff>>) -> laravel::Result<()> {
    let mut staff = event.model.clone();

    staff.load_missing(SongStaff::song).await?;

    let description = format!(
        "Song '**{}**' has been attached to {} '**{} ({})**'.",
        staff.song.get_name().await?,
        staff.label(),
        staff.get_name().await?,
        &staff.role,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn song_staff_updated(event: Event<Updated<SongStaff>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut staff = event.model.clone();

    staff.load_missing(SongStaff::song).await?;

    let description = format!(
        "Song '**{}**' for {} '**{} ({})**' has been updated.",
        staff.song.get_name().await?,
        staff.label(),
        staff.get_name().await?,
        &staff.role,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn song_staff_deleted(event: Event<Deleted<SongStaff>>) -> laravel::Result<()> {
    let mut staff = event.model.clone();

    staff.load_missing(SongStaff::song).await?;

    let description = format!(
        "Song '**{}**' has been detached from {} '**{} ({})**'.",
        staff.song.get_name().await?,
        staff.label(),
        staff.get_name().await?,
        &staff.role,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
