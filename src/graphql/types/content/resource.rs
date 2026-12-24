use async_graphql::{ComplexObject, SimpleObject};
use laravel::time::Timestamp;

use crate::Result;
use crate::enums::LocalizedEnum;
use crate::enums::content::ResourceSite;
use crate::graphql::utils::format_datetime;
use crate::models::content::{DraftResource, Resource};

/// Represents a site with supplementary information for another resource such as an anime or artist.
///
/// For example, the Bakemonogatari anime has MyAnimeList, AniList and AniDB resources.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct ExternalResource {
    /// The primary key of the resource
    pub id: u64,
    /// The primary key of the resource in the external site
    pub external_id: Option<i32>,
    /// The URL of the external site
    pub link: String,
    /// The external site that the resource belongs to
    pub site: ResourceSite,
    /// The localized string value of the site field
    pub site_localized: String,
    /// Used to distinguish resources that map to the same resourceable
    pub r#as: Option<String>,

    #[graphql(skip)]
    pub created_at: Timestamp,
    #[graphql(skip)]
    pub updated_at: Timestamp,
}

#[ComplexObject]
impl ExternalResource {
    /// The date that the resource was created
    async fn created_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }

    async fn updated_at(&self, #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String) -> Result<String> {
        format_datetime(&self.updated_at, &format)
    }
}

impl From<Resource> for ExternalResource {
    fn from(model: Resource) -> Self {
        Self {
            id: model.id,
            external_id: model.external_id,
            link: model.link,
            site: model.site,
            site_localized: model.site.localize().to_string(),
            r#as: model.r#as,
            created_at: model.created_at,
            updated_at: model.updated_at,
        }
    }
}

#[derive(SimpleObject)]
pub struct DraftExternalResource {
    pub id: u64,
    pub external_id: Option<i32>,
    pub link: Option<String>,
    pub site: Option<ResourceSite>,
    pub r#as: Option<String>,
}

impl From<DraftResource> for DraftExternalResource {
    fn from(model: DraftResource) -> Self {
        Self {
            id: model.id,
            external_id: model.external_id,
            link: model.link,
            site: model.site,
            r#as: model.r#as,
        }
    }
}
