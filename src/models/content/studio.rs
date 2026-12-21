use laravel::model::{BelongsToMany, Hooks, MorphMany, MorphRelation, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::anime_studios::AnimeStudioPivot;
use crate::models::content::{Anime, Image, Resource};
use crate::search::documents::StudioDocument;

#[model(table = "studios", morph = "studio", hooks, searchable(document = StudioDocument))]
pub struct Studio {
    #[key]
    #[column("studio_id")]
    pub id: u64,
    pub slug: String,
    pub name: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[morph_many(Image::imageable)]
    pub images: MorphMany<Image>,

    #[morph_many(Resource::resourceable)]
    pub resources: MorphMany<Resource>,

    #[belongs_to_many(foreign_join_key = "studio_id", related_join_key = "anime_id")]
    pub anime: BelongsToMany<Anime, AnimeStudioPivot>,
}

#[model(table = "draft_studios")]
pub struct DraftStudio {
    #[key]
    pub id: u64,
    pub slug: Option<String>,
    pub name: Option<String>,
    #[default]
    pub created_at: Timestamp,
}

impl Nameable for Studio {
    fn label(&self) -> &'static str {
        "Studio"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.name.clone())
    }
}

impl Hooks for Studio {
    async fn deleting(&self) -> laravel::Result<()> {
        for model in Resource::query().filter(Resource::resourceable.is(self)).get().await? {
            model.delete().await?;
        }

        for model in Image::query().filter(Image::imageable.is(self)).get().await? {
            model.delete().await?;
        }

        Ok(())
    }
}
