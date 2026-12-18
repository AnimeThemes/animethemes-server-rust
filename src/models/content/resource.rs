use laravel::model::{MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;

use crate::enums::content::ResourceSite;
use crate::models::content::{Anime, Artist, Entry, Song, Studio};

#[morph]
pub enum ResourceableType {
    Anime(Anime),
    Artist(Artist),
    Entry(Entry),
    Song(Song),
    Studio(Studio),
}

#[model(table = "resources")]
pub struct Resource {
    #[key]
    #[column("resource_id")]
    pub id: u64,
    pub external_id: Option<i32>,
    pub link: String,
    pub site: ResourceSite,
    pub r#as: Option<String>,
    pub resourceable_type: MorphType<ResourceableType>,
    pub resourceable_id: u64,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[morph_to]
    pub resourceable: MorphTo<ResourceableType>,
}

#[model(table = "draft_resources")]
pub struct DraftResource {
    #[key]
    pub id: u64,
    pub external_id: Option<i32>,
    pub link: Option<String>,
    pub site: Option<ResourceSite>,
    pub r#as: Option<String>,
    #[default]
    pub created_at: Timestamp,
}
