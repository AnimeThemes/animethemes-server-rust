use laravel::config::Section;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_script_downloading(config: Section<FeaturesConfig>) -> bool {
    config.allow_script_downloading
}
