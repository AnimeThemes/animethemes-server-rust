use laravel::db::Builder;
use laravel::model::Relation;
use laravel::search::{Document, Searchable};

use crate::enums::LocalizedEnum;
use crate::models::content::{Anime, Theme};

#[derive(Debug, Clone, Document)]
pub struct ThemeDocument {
    #[search(filterable)]
    pub r#type: i32,

    pub sequence: Option<i32>,

    #[search(weight = 6)]
    pub type_sequence: String,

    #[search(text, sortable, weight = 6)]
    pub anime_title: String,

    #[search(weight = 5)]
    pub anime_title_english: Option<String>,

    #[search(weight = 5)]
    pub anime_title_native: Option<String>,

    #[search(weight = 4)]
    pub anime_synonyms: String,

    #[search(sortable)]
    pub anime_year: Option<i32>,

    #[search(sortable)]
    pub anime_season: Option<i32>,

    #[search(text, filterable, sortable, weight = 10)]
    pub song_title: Option<String>,

    #[search(weight = 8)]
    pub song_title_native: Option<String>,

    #[search(sortable)]
    pub created_at: i64,
}

impl From<&Theme> for ThemeDocument {
    fn from(model: &Theme) -> Self {
        Self {
            r#type: model.r#type as i32,
            sequence: model.sequence,
            type_sequence: format!("{}{}", model.r#type.localize(), model.sequence.unwrap_or(1)),

            anime_title: model.anime.title.clone(),
            anime_title_english: model.anime.title_english.clone(),
            anime_title_native: model.anime.title_native.clone(),
            anime_synonyms: model
                .anime
                .synonyms
                .iter()
                .map(|s| s.text.clone())
                .collect::<Vec<_>>()
                .join("\n"),

            anime_year: model.anime.year,
            anime_season: model.anime.season.clone().map(|v| v as i32),

            song_title: model.song.as_ref().and_then(|s| s.title.clone()),
            song_title_native: model.song.as_ref().and_then(|s| s.title_native.clone()),
            created_at: model.created_at.as_second(),
        }
    }
}

impl Searchable for Theme {
    fn indexed(query: Builder<Self>) -> Builder<Self> {
        query.with((Theme::anime.with(Anime::synonyms), Theme::song))
    }
}
