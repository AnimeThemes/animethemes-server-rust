use laravel::config::Section;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_playlist_management(config: Section<FeaturesConfig>) -> bool {
    config.allow_playlist_management
}
