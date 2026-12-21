use laravel::model::{HasMany, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::config::media::MediaConfig;
use crate::http::handlers::streams;
use crate::models::Nameable;
use crate::models::content::Video;

#[model(table = "audios")]
pub struct Audio {
    #[key]
    #[column("audio_id")]
    pub id: u64,
    pub basename: String,
    pub filename: String,
    pub mimetype: String,
    pub path: String,
    pub size: i32,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "audio_id")]
    pub videos: HasMany<Video>,
}

impl Audio {
    pub fn link(&self) -> laravel::Result<String> {
        let domain = laravel::config().section::<MediaConfig>().audio_domain.clone();

        streams::public_link(
            route!(streams::audio_stream::show, basename = self.basename.as_str())?,
            domain.as_deref(),
        )
    }
}

impl Nameable for Audio {
    fn label(&self) -> &'static str {
        "Audio"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.basename.clone())
    }
}
