use laravel::config::Section;
use laravel::feature;
use laravel::queue::{Attempt, Next, Queueable, job, middleware};
use laravel::rate_limit::{self, Limit};
use laravel::time::ToSpan;
use serenity::all::{ChannelId, Http};

use crate::config::services::Services;
use crate::features;

#[middleware]
pub async fn throttle_discord(attempt: &Attempt, next: Next) -> laravel::Result<()> {
    let quota = rate_limit::attempt("discord", Limit::per(1, 3.seconds())).await?;

    if quota.is_err() {
        attempt.release(5.seconds());
        return Ok(());
    }

    next.run().await
}

#[derive(Queueable)]
pub struct SendDiscordNotificationJob {
    pub channel_id: u64,
    pub message: serde_json::Value,
}

#[job(
    queue = "discord",
    backoff = 60.seconds(),
    retry_for = 15.minutes(),
)]
impl SendDiscordNotificationJob {
    fn middleware(&self) -> throttle_discord {
        throttle_discord
    }

    async fn handle(self, config: Section<Services>) -> laravel::Result<()> {
        if !feature::active(features::allow_discord_notifications).await? {
            return Ok(());
        }

        let Some(discord_token) = config.discord_token.clone() else {
            return Ok(());
        };

        let http = Http::new(&discord_token);

        http.send_message(ChannelId::new(self.channel_id), Vec::new(), &self.message)
            .await?;

        Ok(())
    }
}
