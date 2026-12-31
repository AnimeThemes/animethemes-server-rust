use laravel::event::{Event, listener};
use laravel::model::{Created, Updated};

use super::admin_channel;
use crate::events::discord::{ModelNotification, dispatch_discord_notification};
use crate::models::auth::User;

#[listener]
pub async fn user_created(event: Event<Created<User>>) -> laravel::Result<()> {
    let description = format!("User '**{}**' has been created.", event.model.name);

    let notification = ModelNotification::created(admin_channel(), description);

    dispatch_discord_notification(&notification).await
}

#[listener]
pub async fn user_updated(event: Event<Updated<User>>) -> laravel::Result<()> {
    let description = format!("User '**{}**' has been updated.", event.model.name);

    let notification = ModelNotification::updated(admin_channel(), description, &event.model, &event.changes);

    dispatch_discord_notification(&notification).await
}
