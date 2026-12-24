use async_graphql::connection::{Connection, Edge, EmptyFields};
use async_graphql::{ComplexObject, Context, SimpleObject};

use crate::Result;
use crate::graphql::loaders::content::series::series_anime::SeriesAnimeLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::anime::Anime;
use crate::graphql::types::content::anime_series::{AnimeSeriesEdgeFields, SeriesAnimeConnection, SeriesAnimeEdge};
use crate::models::content::{DraftSeries as DraftSeriesModel, Series as SeriesModel};

#[derive(SimpleObject)]
pub struct SeriesTitle {
    romaji: String,
}

/// Represents a collection of related anime.
///
/// For example, the Monogatari series is the collection of the Bakemonogatari anime and its related productions.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Series {
    /// The primary key of the resource
    pub id: u64,
    /// The primary title of the series
    pub title: SeriesTitle,
    /// The URL slug & route key of the resource
    pub slug: String,
}

#[ComplexObject]
impl Series {
    /// The URL for the series page on the website
    async fn site_url(&self, _ctx: &Context<'_>) -> String {
        format!("https://animethemes.moe/series/{}", self.slug)
    }

    async fn anime(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Connection<u64, Anime, EmptyFields, AnimeSeriesEdgeFields, SeriesAnimeConnection, SeriesAnimeEdge>>
    {
        let loader = ctx.data_unchecked::<SharedDataLoader<SeriesAnimeLoader>>();

        let rows = loader.load_one(self.id).await?.unwrap_or_default();

        let mut connection = Connection::with_additional_fields(false, false, EmptyFields);

        for (pivot, series) in rows {
            connection.edges.push(Edge::with_additional_fields(
                series.id,
                series.into(),
                AnimeSeriesEdgeFields {
                    id: pivot.id,
                    created_at: pivot.created_at,
                    updated_at: pivot.updated_at,
                },
            ));
        }

        Ok(connection)
    }
}

impl From<SeriesModel> for Series {
    fn from(model: SeriesModel) -> Self {
        Self {
            id: model.id,
            slug: model.slug,
            title: SeriesTitle { romaji: model.title },
        }
    }
}

#[derive(SimpleObject)]
pub struct DraftSeriesTitle {
    romaji: Option<String>,
}

#[derive(SimpleObject)]
pub struct DraftSeries {
    pub id: u64,
    pub title: DraftSeriesTitle,
    pub slug: Option<String>,
}

impl From<DraftSeriesModel> for DraftSeries {
    fn from(model: DraftSeriesModel) -> Self {
        Self {
            id: model.id,
            slug: model.slug,
            title: DraftSeriesTitle { romaji: model.title },
        }
    }
}
