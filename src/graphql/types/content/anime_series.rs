use async_graphql::connection::{ConnectionNameType, EdgeNameType};
use async_graphql::dataloader::DataLoader;
use async_graphql::{ComplexObject, Context, OutputType, Result, SimpleObject};

use crate::entities::content::anime_series;
use crate::graphql::loaders::content::global::anime::AnimeLoader;
use crate::graphql::loaders::content::global::series::SeriesLoader;
use crate::graphql::types::content::anime::Anime;
use crate::graphql::types::content::series::Series;
use crate::graphql::utils::format_datetime;

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct AnimeSeriesEdgeFields {
    pub id: u64,
    #[graphql(skip)]
    pub created_at: time::OffsetDateTime,
    #[graphql(skip)]
    pub updated_at: time::OffsetDateTime,
}

#[ComplexObject]
impl AnimeSeriesEdgeFields {
    /// The date that the resource was created
    async fn created_at(
        &self,
        #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String,
    ) -> Result<String> {
        format_datetime(&self.created_at, &format)
    }

    /// The date that the resource was updated
    async fn updated_at(
        &self,
        #[graphql(default = "%Y-%m-%d %H:%M:%S")] format: String,
    ) -> Result<String> {
        format_datetime(&self.updated_at, &format)
    }
}

#[derive(SimpleObject)]
#[graphql(complex)]
pub struct AnimeSeries {
    pub id: u64,
    #[graphql(skip)]
    pub anime_id: u64,
    #[graphql(skip)]
    pub series_id: u64,
}

#[ComplexObject]
impl AnimeSeries {
    async fn anime(&self, ctx: &Context<'_>) -> Result<Anime> {
        let loader = ctx.data_unchecked::<DataLoader<AnimeLoader>>();

        let model = loader
            .load_one(self.anime_id)
            .await?
            .ok_or("Anime not found")?;

        Ok(model.into())
    }

    async fn series(&self, ctx: &Context<'_>) -> Result<Series> {
        let loader = ctx.data_unchecked::<DataLoader<SeriesLoader>>();

        let model = loader
            .load_one(self.series_id)
            .await?
            .ok_or("Series not found")?;

        Ok(model.into())
    }
}

impl From<anime_series::Model> for AnimeSeries {
    fn from(model: anime_series::Model) -> Self {
        Self {
            id: model.id,
            anime_id: model.anime_id,
            series_id: model.series_id,
        }
    }
}

pub struct AnimeSeriesEdge;

impl EdgeNameType for AnimeSeriesEdge {
    fn type_name<T: OutputType>() -> String {
        "AnimeSeriesEdge".to_string()
    }
}

pub struct AnimeSeriesConnection;

impl ConnectionNameType for AnimeSeriesConnection {
    fn type_name<T: OutputType>() -> String {
        "AnimeSeriesConnection".to_string()
    }
}

pub struct SeriesAnimeEdge;

impl EdgeNameType for SeriesAnimeEdge {
    fn type_name<T: OutputType>() -> String {
        "SeriesAnimeEdge".to_string()
    }
}

pub struct SeriesAnimeConnection;

impl ConnectionNameType for SeriesAnimeConnection {
    fn type_name<T: OutputType>() -> String {
        "SeriesAnimeConnection".to_string()
    }
}
