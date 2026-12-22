use laravel::model::{BelongsToMany, HasMany, Hooks, MorphMany, MorphRelation, Relation, model};
use laravel::time::Timestamp;

use crate::enums::content::{AnimeFormat, AnimeSeason};
use crate::models::Nameable;
use crate::models::content::anime_series::AnimeSeriesPivot;
use crate::models::content::anime_studios::AnimeStudioPivot;
use crate::models::content::{Entry, Image, Resource, Series, Studio, Synonym, Theme};
use crate::search::documents::AnimeDocument;

#[model(table = "anime", morph = "anime", hooks, searchable(document = AnimeDocument))]
pub struct Anime {
    #[key]
    #[column("anime_id")]
    pub id: u64,
    pub format: Option<AnimeFormat>,
    pub mod_notes: Option<String>,
    pub season: Option<AnimeSeason>,
    pub slug: String,
    pub synopsis: Option<String>,
    pub title: String,
    pub title_english: Option<String>,
    pub title_native: Option<String>,
    pub year: Option<i32>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[morph_many(Synonym::synonymable)]
    pub synonyms: MorphMany<Synonym>,

    #[has_many(foreign_key = "anime_id")]
    pub themes: HasMany<Theme>,

    #[morph_many(Image::imageable)]
    pub images: MorphMany<Image>,

    #[morph_many(Resource::resourceable)]
    pub resources: MorphMany<Resource>,

    #[belongs_to_many(foreign_join_key = "anime_id", related_join_key = "series_id")]
    pub series: BelongsToMany<Series, AnimeSeriesPivot>,

    #[belongs_to_many(foreign_join_key = "anime_id", related_join_key = "studio_id")]
    pub studios: BelongsToMany<Studio, AnimeStudioPivot>,
}

#[model(table = "draft_anime")]
pub struct DraftAnime {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub format: Option<AnimeFormat>,
    pub season: Option<AnimeSeason>,
    pub slug: Option<String>,
    pub synopsis: Option<String>,
    pub title: Option<String>,
    pub title_english: Option<String>,
    pub title_native: Option<String>,
    pub year: Option<i32>,
    #[default]
    pub created_at: Timestamp,
}

impl Nameable for Anime {
    fn label(&self) -> &'static str {
        "Anime"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.title.clone())
    }
}

impl Hooks for Anime {
    async fn deleting(&self) -> laravel::Result<()> {
        for model in Synonym::query().filter(Synonym::synonymable.is(self)).get().await? {
            model.delete().await?;
        }

        for model in Resource::query().filter(Resource::resourceable.is(self)).get().await? {
            model.delete().await?;
        }

        for model in Resource::query()
            .has_where(
                Resource::resourceable.of::<Entry>(),
                Entry::theme.exists_where(Theme::anime_id.eq(self.id)),
            )
            .get()
            .await?
        {
            model.delete().await?;
        }

        for model in Image::query().filter(Image::imageable.is(self)).get().await? {
            model.delete().await?;
        }

        Ok(())
    }
}
