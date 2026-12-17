use laravel::config::Section;
use laravel::feature::flag;

use crate::config::features::FeaturesConfig;

#[flag]
pub fn allow_submissions(config: Section<FeaturesConfig>) -> bool {
    config.allow_submissions
}
