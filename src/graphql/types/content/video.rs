use async_graphql::connection::{Connection, Edge, EmptyFields};
use async_graphql::{ComplexObject, Context, SimpleObject};

use crate::Result;
use crate::enums::LocalizedEnum;
use crate::enums::content::{VideoOverlap, VideoSource};
use crate::graphql::loaders::content::global::audio::AudioLoader;
use crate::graphql::loaders::content::video::video_entries::VideoThemeEntriesLoader;
use crate::graphql::loaders::content::video::video_script::VideoScriptLoader;
use crate::graphql::loaders::content::video::video_tracks::VideoTracksLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::audio::Audio;
use crate::graphql::types::content::entry::Entry;
use crate::graphql::types::content::entry_video::{EntryVideoEdgeFields, VideoEntryConnection, VideoEntryEdge};
use crate::graphql::types::content::videoscript::VideoScript;
use crate::graphql::types::list::track::PlaylistTrack;
use crate::models::content::Video as VideoModel;

/// Represents a WebM of a theme.
///
/// For example, the video Bakemonogatari-OP1.webm represents the WebM of the Bakemonogatari OP1 theme.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Video {
    /// The primary key of the resource
    pub id: u64,
    #[graphql(skip)]
    pub audio_id: Option<u64>,
    /// The basename of the file in storage
    pub basename: String,
    /// The filename of the file in storage
    pub filename: String,
    /// The URL to stream the file from storage
    pub link: String,
    /// Does the video include subtitles of song lyrics?
    pub lyrics: bool,
    /// The media type of the file in storage
    pub mimetype: String,
    /// Is the video creditless?
    pub nc: bool,
    /// The degree to which the sequence and episode content overlap
    pub overlap: VideoOverlap,
    /// The formatted string value of the overlap field
    pub overlap_localized: String,
    /// The path of the file in storage
    pub path: String,
    /// The frame height of the file in storage
    pub resolution: Option<i32>,
    /// The size of the file in storage in Bytes
    pub size: Option<i32>,
    /// Where did this video come from?
    pub source: Option<VideoSource>,
    /// The formatted string value of the source field
    pub source_localized: Option<String>,
    /// Does the video include subtitles of dialogue?
    pub subbed: bool,
    /// The attributes used to distinguish the file within the context of a theme
    pub tags: String,
    /// Is the video an uncensored version of a censored sequence?
    pub uncen: bool,
}

#[ComplexObject]
impl Video {
    async fn entries(
        &self,
        ctx: &Context<'_>,
    ) -> Result<Connection<u64, Entry, EmptyFields, EntryVideoEdgeFields, VideoEntryConnection, VideoEntryEdge>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<VideoThemeEntriesLoader>>();

        let rows = loader.load_one(self.id).await?.unwrap_or_default();

        let mut connection = Connection::with_additional_fields(false, false, EmptyFields);

        for (pivot, model) in rows {
            connection.edges.push(Edge::with_additional_fields(
                model.id,
                model.into(),
                EntryVideoEdgeFields {
                    id: pivot.id,
                    created_at: pivot.created_at,
                    updated_at: pivot.updated_at,
                },
            ));
        }

        Ok(connection)
    }

    async fn audio(&self, ctx: &Context<'_>) -> Result<Option<Audio>> {
        let Some(audio_id) = self.audio_id else {
            return Ok(None);
        };

        let loader = ctx.data_unchecked::<SharedDataLoader<AudioLoader>>();

        Ok(loader.load_one(audio_id).await?.map(Into::into))
    }

    async fn videoscript(&self, ctx: &Context<'_>) -> Result<Option<VideoScript>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<VideoScriptLoader>>();

        let script = loader.load_one(self.id).await?;

        Ok(script.map(Into::into))
    }

    async fn tracks(&self, ctx: &Context<'_>) -> Result<Vec<PlaylistTrack>> {
        let loader = ctx.data_unchecked::<SharedDataLoader<VideoTracksLoader>>();

        let models = loader.load_one(self.id).await?.unwrap_or_default();

        Ok(models.into_iter().map(PlaylistTrack::from).collect())
    }
}

impl From<VideoModel> for Video {
    fn from(model: VideoModel) -> Self {
        Self {
            id: model.id,
            audio_id: model.audio_id,
            basename: model.basename.clone(),
            filename: model.filename.clone(),
            link: model
                .link()
                .inspect_err(|error| laravel::report(error.clone()))
                .unwrap_or_default(),
            lyrics: model.lyrics,
            mimetype: model.mimetype.clone(),
            nc: model.nc,
            overlap: model.overlap,
            overlap_localized: model.overlap.localize().to_string(),
            path: model.path.clone(),
            resolution: model.resolution,
            size: model.size,
            source: model.source,
            source_localized: model.source.map(|s| s.localize().to_string()),
            subbed: model.subbed,
            tags: model.tags(),
            uncen: model.uncen,
        }
    }
}
