use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::ThemeGroup;

#[listener]
pub async fn group_created(event: Event<Created<ThemeGroup>>) -> laravel::Result<()> {
    let description = format!(
        "Group '**{}**' has been created.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn group_updated(event: Event<Updated<ThemeGroup>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let description = format!(
        "Group '**{}**' has been updated.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn group_deleted(event: Event<Deleted<ThemeGroup>>) -> laravel::Result<()> {
    let description = format!(
        "Group '**{}**' has been deleted.",
        event.model.clone().get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
