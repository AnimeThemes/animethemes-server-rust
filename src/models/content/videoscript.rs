use laravel::model::{BelongsTo, model};
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::config::media::MediaConfig;
use crate::http::handlers::streams;
use crate::models::Nameable;
use crate::models::content::Video;

#[model(table = "video_scripts")]
pub struct VideoScript {
    #[key]
    #[column("script_id")]
    pub id: u64,
    pub video_id: u64,
    pub path: String,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "video_id")]
    pub video: BelongsTo<Video>,
}

impl VideoScript {
    pub fn link(&self) -> laravel::Result<String> {
        let domain = laravel::config().section::<MediaConfig>().script_domain.clone();

        streams::public_link(route!(streams::script_download::show, id = self.id)?, domain.as_deref())
    }
}

impl Nameable for VideoScript {
    fn label(&self) -> &'static str {
        "Video Script"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.path.clone())
    }
}
