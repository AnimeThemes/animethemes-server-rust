use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::Resource;

#[listener]
pub async fn resource_created(event: Event<Created<Resource>>) -> laravel::Result<()> {
    let mut resource = event.model.clone();

    resource.load_missing(Resource::resourceable).await?;

    let description = format!(
        "Resource '**{}**' has been attached to {} '**{}**'.",
        resource.get_name().await?,
        resource.resourceable.label(),
        resource.resourceable.get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn resource_updated(event: Event<Updated<Resource>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut resource = event.model.clone();

    resource.load_missing(Resource::resourceable).await?;

    let description = format!(
        "Resource '**{}**' for {} '**{}**' has been updated.",
        resource.get_name().await?,
        resource.resourceable.label(),
        resource.resourceable.get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn resource_deleted(event: Event<Deleted<Resource>>) -> laravel::Result<()> {
    let mut resource = event.model.clone();

    resource.load_missing(Resource::resourceable).await?;

    let description = format!(
        "Resource '**{}**' has been detached from {} '**{}**'.",
        resource.get_name().await?,
        resource.resourceable.label(),
        resource.resourceable.get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
