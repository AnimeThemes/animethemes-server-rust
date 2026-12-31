use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::Audio;

#[listener]
pub async fn audio_created(event: Event<Created<Audio>>) -> laravel::Result<()> {
    let description = format!(
        "Audio '**{}**' has been created.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn audio_updated(event: Event<Updated<Audio>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let description = format!(
        "Audio '**{}**' has been updated.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn audio_deleted(event: Event<Deleted<Audio>>) -> laravel::Result<()> {
    let description = format!(
        "Audio '**{}**' has been deleted.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
