use async_graphql::connection::{ConnectionNameType, EdgeNameType};
use async_graphql::dataloader::DataLoader;
use async_graphql::{ComplexObject, Context, OutputType, Result, SimpleObject};

use crate::entities::content::anime_studios;
use crate::graphql::loaders::content::global::anime::AnimeLoader;
use crate::graphql::loaders::content::global::studio::StudioLoader;
use crate::graphql::types::content::anime::Anime;
use crate::graphql::types::content::studio::Studio;
use crate::graphql::utils::format_datetime;

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct AnimeStudioEdgeFields {
    pub id: u64,
    #[graphql(skip)]
    pub created_at: time::OffsetDateTime,
    #[graphql(skip)]
    pub updated_at: time::OffsetDateTime,
}

#[ComplexObject]
impl AnimeStudioEdgeFields {
    async fn created_at(
        &self,
        #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String,
    ) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }

    async fn updated_at(
        &self,
        #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String,
    ) -> Result<String> {
        format_datetime(&self.updated_at, &format)
    }
}

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct AnimeStudio {
    pub id: u64,
    #[graphql(skip)]
    pub anime_id: u64,
    #[graphql(skip)]
    pub studio_id: u64,
}

#[ComplexObject]
impl AnimeStudio {
    async fn anime(&self, ctx: &Context<'_>) -> Result<Anime> {
        let loader = ctx.data_unchecked::<DataLoader<AnimeLoader>>();

        let model = loader
            .load_one(self.anime_id)
            .await?
            .ok_or("Anime not found")?;

        Ok(model.into())
    }

    async fn studio(&self, ctx: &Context<'_>) -> Result<Studio> {
        let loader = ctx.data_unchecked::<DataLoader<StudioLoader>>();

        let model = loader
            .load_one(self.studio_id)
            .await?
            .ok_or("Studio not found")?;

        Ok(model.into())
    }
}

impl From<anime_studios::Model> for AnimeStudio {
    fn from(model: anime_studios::Model) -> Self {
        Self {
            id: model.id,
            anime_id: model.anime_id,
            studio_id: model.studio_id,
        }
    }
}

pub struct AnimeStudioEdge;

impl EdgeNameType for AnimeStudioEdge {
    fn type_name<T: OutputType>() -> String {
        "AnimeStudioEdge".to_string()
    }
}

pub struct AnimeStudioConnection;

impl ConnectionNameType for AnimeStudioConnection {
    fn type_name<T: OutputType>() -> String {
        "AnimeStudioConnection".to_string()
    }
}

pub struct StudioAnimeEdge;

impl EdgeNameType for StudioAnimeEdge {
    fn type_name<T: OutputType>() -> String {
        "StudioAnimeEdge".to_string()
    }
}

pub struct StudioAnimeConnection;

impl ConnectionNameType for StudioAnimeConnection {
    fn type_name<T: OutputType>() -> String {
        "StudioAnimeConnection".to_string()
    }
}
