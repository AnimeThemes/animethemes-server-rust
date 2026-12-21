use laravel::event::{Event, listener};
use laravel::model::{Created, Updated};
use serenity::all::CreateMessage;

use crate::config::services::Services;
use crate::events::discord::{DiscordNotifiableEvent, created_embed, dispatch_discord_notification, updated_embed};
use crate::models::auth::User;
use crate::models::list::Playlist;

#[listener]
pub async fn user_created(event: Event<Created<User>>) -> laravel::Result<()> {
    dispatch_discord_notification(&*event).await
}

#[listener]
pub async fn user_updated(event: Event<Updated<User>>) -> laravel::Result<()> {
    dispatch_discord_notification(&*event).await
}

#[listener]
pub async fn playlist_created(event: Event<Created<Playlist>>) -> laravel::Result<()> {
    dispatch_discord_notification(&*event).await
}

impl DiscordNotifiableEvent for Created<User> {
    fn get_discord_channel(&self) -> u64 {
        let config = laravel::config();
        let config = config.section::<Services>();

        config
            .discord_admin_channel_id
            .expect("DISCORD_ADMIN_CHANNEL_ID is required")
    }

    fn get_message(&self, user: Option<&User>) -> CreateMessage {
        let embed = created_embed(user).description(format!("User '**{}**' has been created.", self.model.name));

        CreateMessage::new().embed(embed)
    }
}

impl DiscordNotifiableEvent for Updated<User> {
    fn get_discord_channel(&self) -> u64 {
        let config = laravel::config();
        let config = config.section::<Services>();

        config
            .discord_admin_channel_id
            .expect("DISCORD_ADMIN_CHANNEL_ID is required")
    }

    fn get_message(&self, user: Option<&User>) -> CreateMessage {
        let embed = updated_embed(user, &self.model, &self.changes)
            .description(format!("User '**{}**' has been updated.", self.model.name));

        CreateMessage::new().embed(embed)
    }
}

impl DiscordNotifiableEvent for Created<Playlist> {
    fn get_discord_channel(&self) -> u64 {
        let config = laravel::config();
        let config = config.section::<Services>();

        config
            .discord_admin_channel_id
            .expect("DISCORD_ADMIN_CHANNEL_ID is required")
    }

    fn get_message(&self, user: Option<&User>) -> CreateMessage {
        let embed = created_embed(user).description(format!("Playlist '**{}**' has been created.", self.model.name));

        CreateMessage::new().embed(embed)
    }
}
