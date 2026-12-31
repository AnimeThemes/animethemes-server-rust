use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::VideoScript;

#[listener]
pub async fn video_script_created(event: Event<Created<VideoScript>>) -> laravel::Result<()> {
    let description = format!(
        "Video Script '**{}**' has been created.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn video_script_updated(event: Event<Updated<VideoScript>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let description = format!(
        "Video Script '**{}**' has been updated.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn video_script_deleted(event: Event<Deleted<VideoScript>>) -> laravel::Result<()> {
    let description = format!(
        "Video Script '**{}**' has been deleted.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
