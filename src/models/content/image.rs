use laravel::db::Builder;
use laravel::model::{Column, Draft, HasMany, Hooks, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;
use laravel_sortable::Sortable;

use crate::enums::content::ImageFacet;
use crate::models::Nameable;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Anime, Artist, Studio, SubmissionChange};

#[morph]
pub enum ImageableType {
    Anime(Anime),
    Artist(Artist),
    Studio(Studio),
}

#[model(table = "images", hooks)]
pub struct Image {
    #[key]
    #[column("image_id")]
    pub id: u64,
    pub facet: ImageFacet,
    pub path: String,
    pub depth: i64,
    pub imageable_type: Option<MorphType<ImageableType>>,
    pub imageable_id: Option<u64>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[morph_to]
    pub imageable: MorphTo<Option<ImageableType>>,
}

impl Sortable for Image {
    fn order_column() -> Column<Self, i64> {
        Self::depth
    }

    fn build_sort_query(model: &laravel_sortable::SortSubject<'_, Self>) -> Builder<Self> {
        let imageable_type = model.get(Self::imageable_type).copied().unwrap_or_default();
        let imageable_id = model.get(Self::imageable_id).copied().unwrap_or_default();

        let facet = model.get(Self::facet).copied().unwrap_or(ImageFacet::LargeCover);

        Self::query().filter(
            Self::imageable_type.eq(imageable_type) & Self::imageable_id.eq(imageable_id) & Self::facet.eq(facet),
        )
    }
}

#[model(table = "draft_images")]
pub struct DraftImage {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub facet: Option<ImageFacet>,
    pub path: Option<String>,
    pub mimetype: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "image_submission_id")]
    pub changes: HasMany<SubmissionChange>,
}

impl Nameable for Image {
    fn label(&self) -> &'static str {
        "Image"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.path.clone())
    }
}

impl Nameable for ImageableType {
    fn label(&self) -> &'static str {
        match self {
            Self::Anime(model) => model.label(),
            Self::Artist(model) => model.label(),
            Self::Studio(model) => model.label(),
        }
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        match self {
            Self::Anime(model) => model.get_name().await,
            Self::Artist(model) => model.get_name().await,
            Self::Studio(model) => model.get_name().await,
        }
    }
}

impl Hooks for Image {
    async fn creating(draft: &mut Draft<Self>) -> laravel::Result<()> {
        laravel_sortable::creating(draft).await
    }

    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<Image>([self.id]).await?;

        Ok(())
    }
}
