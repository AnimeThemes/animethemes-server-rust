use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use super::content_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::AnimeSeries;

#[listener]
pub async fn anime_series_created(event: Event<Created<AnimeSeries>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing((AnimeSeries::anime, AnimeSeries::series)).await?;

    let description = format!(
        "Anime '**{}**' has been attached to Series '**{}**'.",
        model.anime.get_name().await?,
        model.series.get_name().await?,
    );

    let notification = ModelNotification::created(content_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn anime_series_updated(event: Event<Updated<AnimeSeries>>) -> laravel::Result<()> {
    if !has_reported_changes(&event.changes) {
        return Ok(());
    }

    let mut model = event.model.clone();

    model.load_missing((AnimeSeries::anime, AnimeSeries::series)).await?;

    let description = format!(
        "Anime '**{}**' for Series '**{}**' has been updated.",
        model.anime.get_name().await?,
        model.series.get_name().await?,
    );

    let notification = ModelNotification::updated(content_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn anime_series_deleted(event: Event<Deleted<AnimeSeries>>) -> laravel::Result<()> {
    let mut model = event.model.clone();

    model.load_missing((AnimeSeries::anime, AnimeSeries::series)).await?;

    let description = format!(
        "Anime '**{}**' has been detached from Series '**{}**'.",
        model.anime.get_name().await?,
        model.series.get_name().await?,
    );

    let notification = ModelNotification::deleted(content_channel(), description);

    dispatch_discord_notification(&notification).await
}
