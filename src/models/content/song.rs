use laravel::model::{HasMany, MorphMany, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::{Resource, Theme};
use crate::search::documents::SongDocument;

#[model(table = "songs", searchable(document = SongDocument))]
pub struct Song {
    #[key]
    #[column("song_id")]
    pub id: u64,
    pub title: Option<String>,
    pub title_native: Option<String>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "song_id")]
    pub themes: HasMany<Theme>,

    #[morph_many(Resource::resourceable)]
    pub resources: MorphMany<Resource>,
}

#[model(table = "draft_songs")]
pub struct DraftSong {
    #[key]
    pub id: u64,
    pub title: Option<String>,
    pub title_native: Option<String>,
    #[default]
    pub created_at: Timestamp,
}

impl Nameable for Song {
    fn label(&self) -> &'static str {
        "Song"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.title.clone().unwrap_or_else(|| self.id.to_string()))
    }
}
