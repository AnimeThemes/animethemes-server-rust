use laravel::config::Section;
use laravel::event::{Event, listener};
use laravel::model::Deleted;
use laravel::storage::{self, NotFound};

use crate::config::media::MediaConfig;
use crate::events::storage::StoredFileOrphaned;
use crate::models::content::{Audio, Image, Video, VideoScript};

#[listener]
pub async fn remove_deleted_video(event: Event<Deleted<Video>>, config: Section<MediaConfig>) -> laravel::Result<()> {
    StoredFileOrphaned {
        disks: config.video_disks.clone(),
        path: event.model.path.clone(),
    }
    .dispatch()
    .await
}

#[listener]
pub async fn remove_deleted_audio(event: Event<Deleted<Audio>>, config: Section<MediaConfig>) -> laravel::Result<()> {
    StoredFileOrphaned {
        disks: config.audio_disks.clone(),
        path: event.model.path.clone(),
    }
    .dispatch()
    .await
}

#[listener]
pub async fn remove_deleted_video_script(
    event: Event<Deleted<VideoScript>>,
    config: Section<MediaConfig>,
) -> laravel::Result<()> {
    StoredFileOrphaned {
        disks: vec![config.script_disk.clone()],
        path: event.model.path.clone(),
    }
    .dispatch()
    .await
}

#[listener]
pub async fn remove_deleted_image(event: Event<Deleted<Image>>, config: Section<MediaConfig>) -> laravel::Result<()> {
    StoredFileOrphaned {
        disks: vec![config.image_disk.clone()],
        path: event.model.path.clone(),
    }
    .dispatch()
    .await
}

#[listener(queued, tries = 3, backoff = 30.seconds())]
pub async fn remove_from_storage(event: Event<StoredFileOrphaned>) -> laravel::Result<()> {
    for disk in &event.disks {
        match storage::disk(disk)?.delete(&event.path).await {
            Err(error) if !error.is::<NotFound>() => return Err(error),
            _ => {}
        }
    }

    Ok(())
}
