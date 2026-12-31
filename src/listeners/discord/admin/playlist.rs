use laravel::event::{Event, listener};
use laravel::model::Created;

use super::admin_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification};
use crate::models::list::Playlist;

#[listener]
pub async fn playlist_created(event: Event<Created<Playlist>>) -> laravel::Result<()> {
    let description = format!("Playlist '**{}**' has been created.", event.model.name);

    let notification = ModelNotification::created(admin_channel(), description);

    dispatch_discord_notification(&notification).await
}
