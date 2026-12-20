use laravel::queue::{Queueable, job};

use crate::actions::entities::content::backfill_audio::BackfillAudioAction;
use crate::models::content::Video;

#[derive(Queueable)]
pub struct BackfillAudioJob {
    pub video_id: u64,
    pub derive_source_video: bool,
    pub overwrite_audio: bool,
    pub replace_related_audio: bool,
}

#[job(tries = 1, timeout = 15.minutes())]
impl BackfillAudioJob {
    async fn handle(self) -> laravel::Result<()> {
        let Some(video) = Video::find(self.video_id).await? else {
            return Ok(());
        };

        BackfillAudioAction {
            video,
            derive_source_video: self.derive_source_video,
            overwrite_audio: self.overwrite_audio,
            replace_related_audio: self.replace_related_audio,
        }
        .handle()
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))
    }
}
