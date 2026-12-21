use laravel::db::Builder;
use laravel::model::Relation;
use laravel::search::Searchable;

use crate::enums::LocalizedEnum;
use crate::models::content::{Anime, Entry, Theme};

#[derive(Debug, Clone, laravel::search::Document)]
pub struct EntryDocument {
    #[search]
    pub version: String,

    #[search(weight = 6)]
    pub type_sequence_version: String,

    #[search(weight = 10)]
    pub song_title: Option<String>,

    #[search(weight = 8)]
    pub song_title_native: Option<String>,

    #[search(weight = 6)]
    pub anime_title: String,

    #[search(weight = 5)]
    pub anime_title_english: Option<String>,

    #[search(weight = 5)]
    pub anime_title_native: Option<String>,

    #[search(weight = 4)]
    pub anime_synonyms: String,

    #[search(sortable)]
    pub created_at: i64,
}

impl From<&Entry> for EntryDocument {
    fn from(model: &Entry) -> Self {
        let theme = &model.theme;
        let anime = &theme.anime;
        let song = &theme.song;

        let version = format!("v{}", model.version);

        let theme_type_sequence = format!("{}{}", model.theme.r#type.localize(), model.theme.sequence.unwrap_or(1));

        Self {
            type_sequence_version: format!("{}{}", theme_type_sequence, version),

            version,

            song_title: song.as_ref().and_then(|s| s.title.clone()),
            song_title_native: song.as_ref().and_then(|s| s.title_native.clone()),

            anime_title: anime.title.clone(),
            anime_title_english: anime.title_english.clone(),
            anime_title_native: anime.title_native.clone(),

            anime_synonyms: anime
                .synonyms
                .iter()
                .map(|synonym| synonym.text.as_str())
                .collect::<Vec<_>>()
                .join("\n"),

            created_at: model.created_at.as_second(),
        }
    }
}

impl Searchable for Entry {
    fn indexed(query: Builder<Self>) -> Builder<Self> {
        query.with(Entry::theme.with((Theme::song, Theme::anime.with(Anime::synonyms))))
    }
}
