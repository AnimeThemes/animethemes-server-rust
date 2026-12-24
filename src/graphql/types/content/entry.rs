use async_graphql::connection::{Connection, Edge, EmptyFields};
use async_graphql::{ComplexObject, Context, SimpleObject};

use crate::Result;
use crate::graphql::loaders::content::entry::entry_resources::EntryResourcesLoader;
use crate::graphql::loaders::content::entry::entry_videos::EntryVideosLoader;
use crate::graphql::loaders::content::global::theme::ThemeLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::entry_video::{EntryVideoConnection, EntryVideoEdge, EntryVideoEdgeFields};
use crate::graphql::types::content::resource::ExternalResource;
use crate::graphql::types::content::theme::Theme;
use crate::graphql::types::content::video::Video;
use crate::models::content::{DraftEntry as DraftEntryModel, Entry as EntryModel};

/// Represents a version of a theme.
///
/// For example, the ED theme of the Bakemonogatari anime has three theme entries to represent three versions.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Entry {
    /// The primary key of the resource
    pub id: u64,
    #[graphql(skip)]
    pub theme_id: u64,
    /// The episodes that the theme is used for
    pub episodes: Option<String>,
    /// The number of favorites recorded for the resource
    pub favorites_count: i32,
    /// Any additional information for this sequence
    pub notes: Option<String>,
    /// Is not safe for work content included?
    pub nsfw: bool,
    /// Is content included that may spoil the viewer?
    pub spoiler: bool,
    /// The number of tracks belonging to the resource
    pub tracks_count: i32,
    /// The version number of the theme
    pub version: i32,
}

#[ComplexObject]
impl Entry {
    async fn theme(&self, ctx: &Context<'_>) -> Result<Theme> {
        let loader = ctx.data_unchecked::<SharedDataLoader<ThemeLoader>>();

        let theme = loader.load_one(self.theme_id).await?.ok_or("Theme not found")?;

        Ok(theme.into())
    }

    async fn resources(&self, ctx: &Context<'_>) -> Result<Vec<ExternalResource>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<EntryResourcesLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(ExternalResource::from).collect())
    }

    async fn videos(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Connection<u64, Video, EmptyFields, EntryVideoEdgeFields, EntryVideoConnection, EntryVideoEdge>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<EntryVideosLoader>>();

        let rows = loader.load_one(self.id).await?.unwrap_or_default();

        let mut connection = Connection::with_additional_fields(false, false, EmptyFields);

        for (pivot, video) in rows {
            connection.edges.push(Edge::with_additional_fields(
                video.id,
                video.into(),
                EntryVideoEdgeFields {
                    id: pivot.id,
                    created_at: pivot.created_at,
                    updated_at: pivot.updated_at,
                },
            ));
        }

        Ok(connection)
    }
}

impl From<EntryModel> for Entry {
    fn from(model: EntryModel) -> Self {
        Self {
            id: model.id,
            theme_id: model.theme_id,
            episodes: model.episodes,
            favorites_count: model.favorites_count,
            notes: model.notes,
            nsfw: model.nsfw,
            spoiler: model.spoiler,
            tracks_count: model.tracks_count,
            version: model.version,
        }
    }
}

#[derive(SimpleObject)]
pub struct DraftEntry {
    pub id: u64,
    pub episodes: Option<String>,
    pub notes: Option<String>,
    pub nsfw: Option<bool>,
    pub spoiler: Option<bool>,
    pub version: Option<i32>,
}

impl From<DraftEntryModel> for DraftEntry {
    fn from(model: DraftEntryModel) -> Self {
        Self {
            id: model.id,
            episodes: model.episodes,
            notes: model.notes,
            nsfw: model.nsfw,
            spoiler: model.spoiler,
            version: model.version,
        }
    }
}
