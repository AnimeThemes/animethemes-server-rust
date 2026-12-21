use laravel::config::Section;
use laravel::routing::Params;
use laravel::storage::{self, FileResponse};

use crate::config::media::MediaConfig;
use crate::models::content::VideoScript;

pub async fn show(Params(id): Params<i32>, config: Section<MediaConfig>) -> laravel::Result<FileResponse> {
    let script = VideoScript::query().find_or_fail(id).await?;

    Ok(storage::disk(&config.script_disk)?.download(script.path.as_str())?)
}
