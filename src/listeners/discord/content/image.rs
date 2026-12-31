use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::Image;

#[listener]
pub async fn image_created(event: Event<Created<Image>>) -> laravel::Result<()> {
    let mut image = event.model.clone();

    image.load_missing(Image::imageable).await?;

    let description = match image.imageable.as_mut() {
        Some(owner) => {
            format!(
                "Image '**{}**' has been attached to {} '**{}**'.",
                image.path,
                owner.label(),
                owner.get_name().await?,
            )
        }
        None => format!("Image '**{}**' has been created.", image.path),
    };

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn image_updated(event: Event<Updated<Image>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut image = event.model.clone();

    image.load_missing(Image::imageable).await?;

    let description = match image.imageable.as_mut() {
        Some(owner) => {
            format!(
                "Image '**{}**' for {} '**{}**' has been updated.",
                image.path,
                owner.label(),
                owner.get_name().await?,
            )
        }
        None => format!("Image '**{}**' has been updated.", image.path),
    };

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn image_deleted(event: Event<Deleted<Image>>) -> laravel::Result<()> {
    let mut image = event.model.clone();

    image.load_missing(Image::imageable).await?;

    let description = match image.imageable.as_mut() {
        Some(owner) => {
            format!(
                "Image '**{}**' has been detached from {} '**{}**'.",
                image.path,
                owner.label(),
                owner.get_name().await?,
            )
        }
        None => format!("Image '**{}**' has been deleted.", image.path),
    };

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
