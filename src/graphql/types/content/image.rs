use async_graphql::{ComplexObject, SimpleObject};
use laravel::time::{Timestamp, ToSpan};

use crate::Result;
use crate::config::media::MediaConfig;
use crate::enums::LocalizedEnum;
use crate::enums::content::ImageFacet;
use crate::graphql::utils::format_datetime;
use crate::models::content::{DraftImage as DraftImageModel, Image as ImageModel};

/// Represents a visual component for another resource such as an anime or artist.
///
/// For example, the Bakemonogatari anime has two images to represent small and large cover images.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Image {
    /// The primary key of the resource
    pub id: u64,
    /// The component that the resource is intended for
    pub facet: ImageFacet,
    /// The localized string value of the facet field
    pub facet_localized: String,
    /// The path of the file in storage
    pub path: String,
    /// Used to sort the images scoped by their entity
    pub depth: i64,

    #[graphql(skip)]
    pub created_at: Timestamp,
    #[graphql(skip)]
    pub updated_at: Timestamp,
}

#[ComplexObject]
impl Image {
    /// The URL of the file, signed when the disk isn't public
    async fn link(&self) -> Result<String> {
        let disk = laravel::config().section::<MediaConfig>().image_disk.clone();

        let disk = laravel::storage::disk(&disk)?;

        if let Ok(url) = disk.url(&self.path).await {
            return Ok(url);
        }

        Ok(disk.temporary_url(&self.path, 1.days()).await?)
    }

    /// The date that the resource was created
    async fn created_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }

    async fn updated_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.updated_at, &format)
    }
}

impl From<ImageModel> for Image {
    fn from(model: ImageModel) -> Self {
        Self {
            id: model.id,
            facet: model.facet,
            facet_localized: model.facet.localize().to_string(),
            path: model.path.clone(),
            depth: model.depth,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct DraftImage {
    pub id: u64,
    pub facet: Option<ImageFacet>,
    pub mimetype: Option<String>,

    #[graphql(skip)]
    pub path: Option<String>,
    #[graphql(skip)]
    pub created_at: Timestamp,
}

#[ComplexObject]
impl DraftImage {
    async fn link(&self) -> Result<Option<String>> {
        let Some(path) = self.path.as_deref() else {
            return Ok(None);
        };

        let disk = laravel::config().section::<MediaConfig>().image_submission_disk.clone();

        let disk = laravel::storage::disk(&disk)?;

        if !disk.exists(path).await? {
            return Ok(None);
        }

        Ok(Some(disk.temporary_url(path, 30.minutes()).await?))
    }

    async fn created_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }
}

impl From<DraftImageModel> for DraftImage {
    fn from(model: DraftImageModel) -> Self {
        Self {
            id: model.id,
            facet: model.facet,
            mimetype: model.mimetype.clone(),
            path: model.path.clone(),
            created_at: model.created_at,
        }
    }
}
