use laravel::model::{BelongsTo, Hooks, join_row, model};
use laravel::time::Timestamp;

use crate::models::content::submissions::forget_targets;
use crate::models::content::{Anime, Series};

#[model(table = "anime_series", hooks)]
pub struct AnimeSeries {
    #[key]
    pub id: u64,
    pub anime_id: u64,
    pub series_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "anime_id")]
    pub anime: BelongsTo<Anime>,

    #[belongs_to(foreign_key = "series_id")]
    pub series: BelongsTo<Series>,
}

#[join_row(table = "anime_series")]
pub struct AnimeSeriesPivot {
    pub anime_id: u64,
    pub series_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,
}

impl Hooks for AnimeSeries {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<AnimeSeries>([self.id]).await?;

        Ok(())
    }
}
