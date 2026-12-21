use laravel::model::{BelongsTo, BelongsToMany, HasOne, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::config::media::MediaConfig;
use crate::enums::LocalizedEnum;
use crate::enums::content::{VideoOverlap, VideoSource};
use crate::http::handlers::streams;
use crate::models::Nameable;
use crate::models::content::entry_videos::EntryVideoPivot;
use crate::models::content::{Audio, Entry, VideoScript};
use crate::search::documents::VideoDocument;

#[model(table = "videos", searchable(document = VideoDocument))]
pub struct Video {
    #[key]
    #[column("video_id")]
    pub id: u64,
    pub audio_id: Option<u64>,
    pub basename: String,
    pub filename: String,
    #[default]
    pub lyrics: bool,
    pub mimetype: String,
    #[default]
    pub nc: bool,
    pub overlap: VideoOverlap,
    pub path: String,
    pub resolution: Option<i32>,
    pub size: Option<i32>,
    pub source: Option<VideoSource>,
    #[default]
    pub subbed: bool,
    #[default]
    pub uncen: bool,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "audio_id")]
    pub audio: BelongsTo<Option<Audio>>,

    #[has_one]
    pub video_script: HasOne<VideoScript>,

    #[belongs_to_many(foreign_join_key = "video_id", related_join_key = "entry_id")]
    pub entries: BelongsToMany<Entry, EntryVideoPivot>,
}

impl Video {
    pub fn link(&self) -> laravel::Result<String> {
        let domain = laravel::config().section::<MediaConfig>().video_domain.clone();

        streams::public_link(
            route!(streams::video_stream::show, basename = self.basename.as_str())?,
            domain.as_deref(),
        )
    }

    pub fn tags(&self) -> String {
        let mut tags: Vec<String> = Vec::new();

        if self.nc {
            tags.push("NC".to_string());
        }

        if let Some(source) = self.source {
            if matches!(source, VideoSource::BD | VideoSource::DVD) {
                tags.push(source.localize().to_string());
            }
        }

        if let Some(resolution) = self.resolution {
            if resolution != 720 {
                tags.push(resolution.to_string());
            }
        }

        if self.subbed {
            tags.push("Subbed".to_string());
        } else if self.lyrics {
            tags.push("Lyrics".to_string());
        }

        tags.join("")
    }

    pub fn priority(&self) -> i32 {
        let mut priority = match self.source {
            Some(VideoSource::BD) => 60,
            Some(VideoSource::DVD) => 50,
            Some(VideoSource::LD) => 40,
            Some(VideoSource::VHS) => 30,
            Some(VideoSource::WEB) => 20,
            Some(VideoSource::RAW) => 10,
            None => 0,
        };

        match self.overlap {
            VideoOverlap::Over => priority -= 8,
            VideoOverlap::Trans => priority -= 5,
            VideoOverlap::None => {}
        }

        if self.lyrics || self.subbed {
            priority -= 1;
        }

        priority
    }
}

impl Nameable for Video {
    fn label(&self) -> &'static str {
        "Video"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.basename.clone())
    }
}
