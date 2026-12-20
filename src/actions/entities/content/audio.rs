use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::storage::{
    MEGABYTE, TemporaryFile, delete_from_disks, dirname, ffprobe, first_stream_of, invalid, join, move_on_disks,
    put_file_to_disks, validate_media_path,
};
use crate::config::media::MediaConfig;
use crate::events::storage::StoredFileOrphaned;
use crate::jobs::BackfillAudioJob;
use crate::models::auth::User;
use crate::models::content::{Audio, Video};
use crate::policies::content::audio::AudioPolicy;
use crate::policies::content::video::VideoPolicy;

pub const MAX_AUDIO_SIZE: u64 = 100 * MEGABYTE;

pub const AUDIO_MIMETYPE: &str = "audio/ogg";

#[derive(InputObject, Validate)]
#[graphql(name = "UploadAudioInput")]
pub struct UploadAudioInput {
    #[validate(exists(Video::id))]
    pub video_id: u64,
}

#[derive(InputObject, Validate)]
#[graphql(name = "MoveAudioInput")]
pub struct MoveAudioInput {
    #[validate(min_length(1), max_length(255))]
    pub path: String,
}

#[derive(InputObject, Validate)]
#[graphql(name = "BackfillAudioInput")]
pub struct BackfillAudioInput {
    #[validate(exists(Video::id))]
    pub video_id: u64,

    pub derive_source_video: bool,

    pub overwrite_audio: bool,

    pub replace_related_audio: bool,
}

pub struct AudioAction;

impl AudioAction {
    pub async fn upload(file: TemporaryFile, input: UploadAudioInput, user: &User) -> Result<u64, AppError> {
        input.validate().await.map_err(AppError::from)?;

        let config = laravel::config().section::<MediaConfig>().clone();

        let mut video = Video::find_or_fail(input.video_id).await?;

        user.authorize(VideoPolicy::update, &video).await?;

        let basename = std::path::Path::new(&file.client_name)
            .with_extension("ogg")
            .to_string_lossy()
            .into_owned();

        let probe = ffprobe(&file.path).await?;

        if !probe["format"]["format_name"]
            .as_str()
            .unwrap_or_default()
            .split(',')
            .any(|format| format == "ogg")
            || first_stream_of(&probe, "audio").is_none()
            || first_stream_of(&probe, "video").is_some()
        {
            return Err(invalid("file", "The file must be an Ogg audio file."));
        }

        let path = join(dirname(&video.path), &basename);

        let previous_path = Audio::query()
            .filter(Audio::basename.eq(basename.as_str()))
            .first()
            .await?
            .map(|audio| audio.path);

        put_file_to_disks(&config.audio_disks, &path, &file.path).await?;

        let result = async {
            let tx = laravel::db::begin().await?;

            let audio = Audio::update_or_create(
                Audio::basename.eq(basename.as_str()),
                Audio::create()
                    .basename(basename.clone())
                    .filename(basename.trim_end_matches(".ogg").to_owned())
                    .path(path.clone())
                    .mimetype(AUDIO_MIMETYPE.to_owned())
                    .size(i32::try_from(file.size).unwrap_or(i32::MAX)),
            )
            .await?;

            video.update().audio_id(Some(audio.id)).await?;

            if let Some(previous_path) = previous_path.as_ref().filter(|previous| **previous != path) {
                StoredFileOrphaned {
                    disks: config.audio_disks.clone(),
                    path: previous_path.clone(),
                }
                .dispatch()
                .await?;
            }

            tx.commit().await?;

            Ok::<u64, AppError>(audio.id)
        }
        .await;

        if result.is_err() && previous_path.as_deref() != Some(path.as_str()) {
            delete_from_disks(&config.audio_disks, &path).await?;
        }

        result
    }

    pub async fn move_to(mut audio: Audio, input: MoveAudioInput, user: &User) -> Result<u64, AppError> {
        input.validate().await.map_err(AppError::from)?;

        user.authorize(AudioPolicy::update, &audio).await?;

        let config = laravel::config().section::<MediaConfig>().clone();

        let (path, basename) = validate_media_path(&input.path, "ogg")?;

        if path == audio.path {
            return Ok(audio.id);
        }

        let taken = Audio::query()
            .filter(Audio::basename.eq(basename.as_str()))
            .filter(Audio::id.ne(audio.id))
            .exists()
            .await?;

        if taken {
            return Err(invalid("path", "Another audio already uses this file name.")).map_err(AppError::from)?;
        }

        let previous_path = audio.path.clone();

        move_on_disks(&config.audio_disks, &previous_path, &path).await?;

        let updated = audio
            .update()
            .basename(basename.clone())
            .filename(basename.trim_end_matches(".ogg").to_owned())
            .path(path.clone())
            .await;

        if let Err(error) = updated {
            let _ = move_on_disks(&config.audio_disks, &path, &previous_path).await;

            return Err(error.into());
        }

        Ok(audio.id)
    }

    pub async fn backfill(input: BackfillAudioInput, user: &User) -> Result<(), AppError> {
        input.validate().await.map_err(AppError::from)?;

        let video = Video::find_or_fail(input.video_id).await?;

        user.authorize(VideoPolicy::update, &video).await?;

        BackfillAudioJob {
            video_id: input.video_id,
            derive_source_video: input.derive_source_video,
            overwrite_audio: input.overwrite_audio,
            replace_related_audio: input.replace_related_audio,
        }
        .dispatch()
        .await?;

        Ok(())
    }

    pub async fn delete(audio: Audio, user: &User) -> Result<(), AppError> {
        user.authorize(AudioPolicy::delete, &audio).await?;

        audio.delete().await?;

        Ok(())
    }
}
