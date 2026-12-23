use laravel::model::{BelongsTo, Hooks, join_row, model};
use laravel::time::Timestamp;

use crate::models::content::submissions::forget_targets;
use crate::models::content::{Anime, Studio};

#[model(table = "anime_studio", hooks)]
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

impl Hooks for AnimeStudio {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<AnimeStudio>([self.id]).await?;

        Ok(())
    }
}
