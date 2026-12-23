use laravel::model::{BelongsToMany, HasMany, Hooks, MorphMany, MorphRelation, Relation, model};
use laravel::time::Timestamp;

use crate::enums::content::{AnimeFormat, AnimeSeason};
use crate::models::Nameable;
use crate::models::content::anime_series::AnimeSeriesPivot;
use crate::models::content::anime_studios::AnimeStudioPivot;
use crate::models::content::submissions::{forget_draft, forget_subject, forget_targets};
use crate::models::content::{
    AnimeSeries, AnimeStudio, Entry, Image, Resource, Series, Studio, SubmissionChange, Synonym, Theme, ThemeStaff,
};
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

#[model(table = "draft_anime", hooks)]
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

    #[has_many(foreign_key = "anime_submission_id")]
    pub changes: HasMany<SubmissionChange>,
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
        forget_subject::<Anime>(self.id).await?;

        forget_targets::<Anime>([self.id]).await?;

        forget_targets::<Theme>(
            Theme::query()
                .filter(Theme::anime_id.eq(self.id))
                .select_column(Theme::id),
        )
        .await?;

        forget_targets::<Entry>(
            Entry::query()
                .filter(Entry::theme.exists_where(Theme::anime_id.eq(self.id)))
                .select_column(Entry::id),
        )
        .await?;

        forget_targets::<ThemeStaff>(
            ThemeStaff::query()
                .filter(ThemeStaff::theme.exists_where(Theme::anime_id.eq(self.id)))
                .select_column(ThemeStaff::id),
        )
        .await?;

        forget_targets::<AnimeSeries>(
            AnimeSeries::query()
                .filter(AnimeSeries::anime_id.eq(self.id))
                .select_column(AnimeSeries::id),
        )
        .await?;

        forget_targets::<AnimeStudio>(
            AnimeStudio::query()
                .filter(AnimeStudio::anime_id.eq(self.id))
                .select_column(AnimeStudio::id),
        )
        .await?;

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

impl Hooks for DraftAnime {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_draft::<DraftAnime>(self.id).await?;

        Ok(())
    }
}
