use laravel::config::Section;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_discord_notifications(config: Section<FeaturesConfig>) -> bool {
    config.allow_discord_notifications
}
