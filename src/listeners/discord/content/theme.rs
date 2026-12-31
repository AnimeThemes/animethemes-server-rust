use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::Theme;

#[listener]
pub async fn theme_created(event: Event<Created<Theme>>) -> laravel::Result<()> {
    let description = format!(
        "Theme '**{}**' has been created.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn theme_updated(event: Event<Updated<Theme>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let description = format!(
        "Theme '**{}**' has been updated.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn theme_deleted(event: Event<Deleted<Theme>>) -> laravel::Result<()> {
    let description = format!(
        "Theme '**{}**' has been deleted.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
