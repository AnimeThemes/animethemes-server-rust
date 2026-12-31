use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::Synonym;

#[listener]
pub async fn synonym_created(event: Event<Created<Synonym>>) -> laravel::Result<()> {
    let mut synonym = event.model.clone();

    synonym.load_missing(Synonym::synonymable).await?;

    let description = format!(
        "Synonym '**{}**' has been created for {} '**{}**'.",
        synonym.get_name().await?,
        synonym.synonymable.label(),
        synonym.synonymable.get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn synonym_updated(event: Event<Updated<Synonym>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut synonym = event.model.clone();

    synonym.load_missing(Synonym::synonymable).await?;

    let description = format!(
        "Synonym '**{}**' has been updated for {} '**{}**'.",
        synonym.get_name().await?,
        synonym.synonymable.label(),
        synonym.synonymable.get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn synonym_deleted(event: Event<Deleted<Synonym>>) -> laravel::Result<()> {
    let mut synonym = event.model.clone();

    synonym.load_missing(Synonym::synonymable).await?;

    let description = format!(
        "Synonym '**{}**' has been deleted for {} '**{}**'.",
        synonym.get_name().await?,
        synonym.synonymable.label(),
        synonym.synonymable.get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
