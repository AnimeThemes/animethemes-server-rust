use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::ArtistMember;

#[listener]
pub async fn artist_member_created(event: Event<Created<ArtistMember>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing(ArtistMember::artist).await?;

    let description = format!(
        "Member '**{}**' has been attached to Artist '**{}**'.",
        model.get_name().await?,
        model.artist.get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn artist_member_updated(event: Event<Updated<ArtistMember>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut model = event.model.clone();

    model.load_missing(ArtistMember::artist).await?;

    let description = format!(
        "Member '**{}**' for Artist '**{}**' has been updated.",
        model.get_name().await?,
        model.artist.get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn artist_member_deleted(event: Event<Deleted<ArtistMember>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing(ArtistMember::artist).await?;

    let description = format!(
        "Member '**{}**' has been detached from Artist '**{}**'.",
        model.get_name().await?,
        model.artist.get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
