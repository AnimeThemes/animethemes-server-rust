use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted};

use super::admin_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification};
use crate::models::admin::Dump;

#[listener]
pub async fn dump_created(event: Event<Created<Dump>>) -> laravel::Result<()> {
    let description = format!("Dump '**{}**' has been created.", event.model.path);

    let notification = ModelNotification::created(admin_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn dump_deleted(event: Event<Deleted<Dump>>) -> laravel::Result<()> {
    let description = format!("Dump '**{}**' has been deleted.", event.model.path);

    let notification = ModelNotification::deleted(admin_channel(), description);

    dispatch_discord_notification(&notification).await
}
