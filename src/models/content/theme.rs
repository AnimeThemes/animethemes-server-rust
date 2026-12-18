use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::enums::content::ThemeType;
use crate::models::content::{Anime, Entry, Song, ThemeGroup};
use crate::search::documents::ThemeDocument;

#[model(table = "themes", searchable(document = ThemeDocument))]
pub struct Theme {
    #[key]
    #[column("theme_id")]
    pub id: u64,
    pub anime_id: u64,
    pub group_id: Option<u64>,
    pub sequence: Option<i32>,
    pub slug: String,
    pub song_id: Option<u64>,
    pub r#type: ThemeType,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "anime_id")]
    pub anime: BelongsTo<Anime>,

    #[belongs_to(foreign_key = "song_id")]
    pub song: BelongsTo<Option<Song>>,

    #[belongs_to(foreign_key = "group_id")]
    pub theme_group: BelongsTo<Option<ThemeGroup>>,

    #[has_many(foreign_key = "theme_id")]
    pub entries: HasMany<Entry>,
}

#[model(table = "draft_themes")]
pub struct DraftTheme {
    #[key]
    pub id: u64,
    pub sequence: Option<i32>,
    pub slug: Option<String>,
    pub r#type: Option<ThemeType>,
    #[default]
    pub created_at: Timestamp,
}
