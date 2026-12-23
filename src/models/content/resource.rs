use laravel::model::{HasMany, Hooks, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;

use crate::enums::content::ResourceSite;
use crate::models::Nameable;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Anime, Artist, Entry, Song, Studio, SubmissionChange};

#[morph]
pub enum ResourceableType {
    Anime(Anime),
    Artist(Artist),
    Entry(Entry),
    Song(Song),
    Studio(Studio),
}

#[model(table = "resources", hooks)]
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
    pub submission_id: u64,
    pub external_id: Option<i32>,
    pub link: Option<String>,
    pub site: Option<ResourceSite>,
    pub r#as: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "resource_submission_id")]
    pub changes: HasMany<SubmissionChange>,
}

impl Nameable for Resource {
    fn label(&self) -> &'static str {
        "Resource"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.link.clone())
    }
}

impl Nameable for ResourceableType {
    fn label(&self) -> &'static str {
        match self {
            Self::Anime(model) => model.label(),
            Self::Artist(model) => model.label(),
            Self::Entry(model) => model.label(),
            Self::Song(model) => model.label(),
            Self::Studio(model) => model.label(),
        }
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        match self {
            Self::Anime(model) => model.get_name().await,
            Self::Artist(model) => model.get_name().await,
            Self::Entry(model) => model.get_name().await,
            Self::Song(model) => model.get_name().await,
            Self::Studio(model) => model.get_name().await,
        }
    }
}

impl Hooks for Resource {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<Resource>([self.id]).await?;

        Ok(())
    }
}
