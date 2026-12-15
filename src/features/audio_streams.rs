use laravel::config::Section;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_audio_streams(config: Section<FeaturesConfig>) -> bool {
    config.allow_audio_streams
}
