use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::EntryVideo;

#[listener]
pub async fn entry_video_created(event: Event<Created<EntryVideo>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing((EntryVideo::video, EntryVideo::entry)).await?;

    let description = format!(
        "Video '**{}**' has been attached to Entry '**{}**'.",
        model.video.get_name().await?,
        model.entry.get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn entry_video_updated(event: Event<Updated<EntryVideo>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut model = event.model.clone();

    model.load_missing((EntryVideo::video, EntryVideo::entry)).await?;

    let description = format!(
        "Video '**{}**' for Entry '**{}**' has been updated.",
        model.video.get_name().await?,
        model.entry.get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn entry_video_deleted(event: Event<Deleted<EntryVideo>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing((EntryVideo::video, EntryVideo::entry)).await?;

    let description = format!(
        "Video '**{}**' has been detached from Entry '**{}**'.",
        model.video.get_name().await?,
        model.entry.get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
