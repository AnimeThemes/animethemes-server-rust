use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::AnimeStudio;

#[listener]
pub async fn anime_studio_created(event: Event<Created<AnimeStudio>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing((AnimeStudio::anime, AnimeStudio::studio)).await?;

    let description = format!(
        "Anime '**{}**' has been attached to Studio '**{}**'.",
        model.anime.get_name().await?,
        model.studio.get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn anime_studio_updated(event: Event<Updated<AnimeStudio>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut model = event.model.clone();

    model.load_missing((AnimeStudio::anime, AnimeStudio::studio)).await?;

    let description = format!(
        "Anime '**{}**' for Studio '**{}**' has been updated.",
        model.anime.get_name().await?,
        model.studio.get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn anime_studio_deleted(event: Event<Deleted<AnimeStudio>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing((AnimeStudio::anime, AnimeStudio::studio)).await?;

    let description = format!(
        "Anime '**{}**' has been detached from Studio '**{}**'.",
        model.anime.get_name().await?,
        model.studio.get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
