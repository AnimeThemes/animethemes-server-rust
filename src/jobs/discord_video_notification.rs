use laravel::config::Section;
use laravel::feature;
use laravel::http::client;
use laravel::queue::{Queueable, job};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::config::services::Services;
use crate::features;
use crate::jobs::discord_notification::throttle_discord;

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiscordVideoNotificationType {
    Added,
    Updated,
}

#[derive(Queueable)]
pub struct SendDiscordVideoNotificationJob {
    pub video_id: u64,
    pub notification_type: DiscordVideoNotificationType,
}

#[job(
    queue = "discord",
    backoff = 60.seconds(),
    retry_for = 15.minutes(),
)]
impl SendDiscordVideoNotificationJob {
    fn middleware(&self) -> throttle_discord {
        throttle_discord
    }

    async fn handle(self, config: Section<Services>) -> laravel::Result<()> {
        if !feature::active(features::allow_discord_notifications).await? {
            return Ok(());
        }

        let (Some(api_url), Some(api_key)) = (&config.discord_bot_api_url, &config.discord_bot_api_key) else {
            return Ok(());
        };

        client::base_url(api_url)
            .header("x-api-key", api_key)
            .accept_json()
            .ensure_successful()
            .post("/notification")
            .json(json!({
                "type": self.notification_type,
                "videos": [{ "videoId": self.video_id }],
            }))
            .await?;

        Ok(())
    }
}
