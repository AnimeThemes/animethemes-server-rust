use laravel::model::{BelongsTo, join_row, model};
use laravel::time::Timestamp;

use crate::models::content::{Anime, Studio};

#[model(table = "anime_studio")]
pub struct AnimeStudio {
    #[key]
    pub id: u64,
    pub anime_id: u64,
    pub studio_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "anime_id")]
    pub anime: BelongsTo<Anime>,

    #[belongs_to(foreign_key = "studio_id")]
    pub studio: BelongsTo<Studio>,
}

#[join_row(table = "anime_studio")]
pub struct AnimeStudioPivot {
    pub anime_id: u64,
    pub studio_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,
}
