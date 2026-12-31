use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::ThemeStaff;

#[listener]
pub async fn theme_staff_created(event: Event<Created<ThemeStaff>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing(ThemeStaff::theme).await?;

    let description = format!(
        "Artist '**{}**' has been attached to Theme '**{}**'.",
        model.get_name().await?,
        model.theme.get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn theme_staff_updated(event: Event<Updated<ThemeStaff>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut model = event.model.clone();

    model.load_missing(ThemeStaff::theme).await?;

    let description = format!(
        "Artist '**{}**' for Theme '**{}**' has been updated.",
        model.get_name().await?,
        model.theme.get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn theme_staff_deleted(event: Event<Deleted<ThemeStaff>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing(ThemeStaff::theme).await?;

    let description = format!(
        "Artist '**{}**' has been detached from Theme '**{}**'.",
        model.get_name().await?,
        model.theme.get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
