use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::model::Relation;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::storage::{
    MEGABYTE, TemporaryFile, delete_from_disks, ffprobe, first_stream_of, invalid, join, move_on_disks,
    put_file_to_disks, validate_media_path,
};
use crate::config::media::MediaConfig;
use crate::enums::LocalizedEnum;
use crate::enums::content::{VideoOverlap, VideoSource};
use crate::events::storage::StoredFileOrphaned;
use crate::graphql::types::Sometimes;
use crate::jobs::{BackfillAudioJob, DiscordVideoNotificationType, SendDiscordVideoNotificationJob};
use crate::models::auth::User;
use crate::models::content::{Anime, Entry, EntryVideo, Theme, Video, VideoScript};
use crate::policies::content::video::VideoPolicy;

pub const MAX_VIDEO_SIZE: u64 = 200 * MEGABYTE;

const VIDEO_MIMETYPE: &str = "video/webm";

#[derive(InputObject, Validate)]
#[graphql(name = "UploadVideoInput")]
pub struct UploadVideoInput {
    #[validate(exists(Entry::id))]
    pub entry_id: Option<u64>,

    pub nc: Option<bool>,

    pub subbed: Option<bool>,

    pub lyrics: Option<bool>,

    pub uncen: Option<bool>,

    pub overlap: Option<VideoOverlap>,

    pub source: Option<VideoSource>,

    pub backfill_audio: Option<bool>,

    pub derive_source_video: Option<bool>,

    pub overwrite_audio: Option<bool>,

    pub replace_related_audio: Option<bool>,
}

#[derive(InputObject, Validate)]
#[graphql(name = "UpdateVideoInput")]
pub struct UpdateVideoInput {
    pub nc: Option<bool>,

    pub subbed: Option<bool>,

    pub lyrics: Option<bool>,

    pub uncen: Option<bool>,

    pub overlap: Option<VideoOverlap>,

    pub source: Sometimes<Option<VideoSource>>,
}

#[derive(InputObject, Validate)]
#[graphql(name = "MoveVideoInput")]
pub struct MoveVideoInput {
    #[validate(min_length(1), max_length(255))]
    pub path: String,
}

pub fn anime_directory(anime: Option<&Anime>) -> String {
    let Some(anime) = anime else {
        return "misc".to_owned();
    };

    match (anime.year, anime.season) {
        (Some(year), _) if year < 2000 => format!("{}0s", year % 100 / 10),
        (Some(year), Some(season)) => format!("{year}/{}", season.localize()),
        _ => "misc".to_owned(),
    }
}

pub struct VideoAction;

impl VideoAction {
    pub async fn upload(file: TemporaryFile, input: UploadVideoInput, user: &User) -> Result<u64, AppError> {
        input.validate().await.map_err(AppError::from)?;

        user.authorize(VideoPolicy::create, ()).await?;

        let config = laravel::config().section::<MediaConfig>().clone();

        let basename = file.basename("webm")?;

        let probe = ffprobe(&file.path).await?;

        if !probe["format"]["format_name"]
            .as_str()
            .unwrap_or_default()
            .split(',')
            .any(|format| format == "webm")
        {
            return Err(invalid("file", "The file must be a WebM video."));
        }

        let video_stream =
            first_stream_of(&probe, "video").ok_or_else(|| invalid("file", "The file has no video stream."))?;

        if probe["streams"].as_array().map_or(0, Vec::len) > 2 {
            return Err(invalid(
                "file",
                "The file must have at most one video and one audio stream.",
            ));
        }

        let resolution = video_stream["height"]
            .as_i64()
            .and_then(|height| i32::try_from(height).ok());

        let entry = match input.entry_id {
            Some(id) => Some(
                Entry::query()
                    .with(Entry::theme.with(Theme::anime))
                    .find_or_fail(id)
                    .await?,
            ),
            None => None,
        };

        let existing = Video::query()
            .with(Video::entries.with(Entry::theme.with(Theme::anime)))
            .filter(Video::basename.eq(basename.as_str()))
            .first()
            .await?;

        let anime = entry.as_ref().map(|entry| &*entry.theme.anime).or_else(|| {
            existing
                .as_ref()
                .and_then(|video| video.entries.first())
                .map(|entry| &*entry.theme.anime)
        });

        let path = join(&anime_directory(anime), &basename);
        let previous_path = existing.as_ref().map(|video| video.path.clone());

        put_file_to_disks(&config.video_disks, &path, &file.path).await?;

        let result = async {
            let tx = laravel::db::begin().await?;

            let values = Video::create()
                .basename(basename.clone())
                .filename(basename.trim_end_matches(".webm").to_owned())
                .path(path.clone())
                .mimetype(VIDEO_MIMETYPE.to_owned())
                .resolution(resolution)
                .size(i32::try_from(file.size).ok())
                .overlap(input.overlap.unwrap_or(VideoOverlap::None))
                .when_some(input.nc, |b, v| b.nc(v))
                .when_some(input.subbed, |b, v| b.subbed(v))
                .when_some(input.lyrics, |b, v| b.lyrics(v))
                .when_some(input.uncen, |b, v| b.uncen(v))
                .when_some(input.source, |b, v| b.source(Some(v)));

            let video = Video::update_or_create(Video::basename.eq(basename.as_str()), values).await?;

            if let Some(entry) = &entry {
                let attached = EntryVideo::query()
                    .filter(EntryVideo::entry_id.eq(entry.id))
                    .filter(EntryVideo::video_id.eq(video.id))
                    .exists()
                    .await?;

                if !attached {
                    EntryVideo::create().entry_id(entry.id).video_id(video.id).await?;
                }
            }

            if let Some(previous_path) = previous_path.as_ref().filter(|previous| **previous != path) {
                StoredFileOrphaned {
                    disks: config.video_disks.clone(),
                    path: previous_path.clone(),
                }
                .dispatch()
                .await?;
            }

            if input.backfill_audio.unwrap_or(true) && first_stream_of(&probe, "audio").is_some() {
                BackfillAudioJob {
                    video_id: video.id,
                    derive_source_video: input.derive_source_video.unwrap_or(true),
                    overwrite_audio: input.overwrite_audio.unwrap_or(existing.is_some()),
                    replace_related_audio: input.replace_related_audio.unwrap_or(false),
                }
                .dispatch()
                .await?;
            }

            SendDiscordVideoNotificationJob {
                video_id: video.id,
                notification_type: if existing.is_some() {
                    DiscordVideoNotificationType::Updated
                } else {
                    DiscordVideoNotificationType::Added
                },
            }
            .dispatch()
            .await?;

            tx.commit().await?;

            Ok::<u64, AppError>(video.id)
        }
        .await;

        if result.is_err() && previous_path.as_deref() != Some(path.as_str()) {
            delete_from_disks(&config.video_disks, &path).await?;
        }

        result
    }

    pub async fn update(mut video: Video, input: UpdateVideoInput, user: &User) -> Result<u64, AppError> {
        input.validate().await.map_err(AppError::from)?;

        user.authorize(VideoPolicy::update, &video).await?;

        video
            .update()
            .when_some(input.nc, |b, v| b.nc(v))
            .when_some(input.subbed, |b, v| b.subbed(v))
            .when_some(input.lyrics, |b, v| b.lyrics(v))
            .when_some(input.uncen, |b, v| b.uncen(v))
            .when_some(input.overlap, |b, v| b.overlap(v))
            .when_defined(input.source, |b, v| b.source(v))
            .await?;

        Ok(video.id)
    }

    pub async fn move_to(mut video: Video, input: MoveVideoInput, user: &User) -> Result<u64, AppError> {
        input.validate().await.map_err(AppError::from)?;

        user.authorize(VideoPolicy::update, &video).await?;

        let config = laravel::config().section::<MediaConfig>().clone();

        let (path, basename) = validate_media_path(&input.path, "webm")?;

        if path == video.path {
            return Ok(video.id);
        }

        let taken = Video::query()
            .filter(Video::basename.eq(basename.as_str()))
            .filter(Video::id.ne(video.id))
            .exists()
            .await?;

        if taken {
            return Err(invalid("path", "Another video already uses this file name."));
        }

        let previous_path = video.path.clone();

        move_on_disks(&config.video_disks, &previous_path, &path).await?;

        let updated = video
            .update()
            .basename(basename.clone())
            .filename(basename.trim_end_matches(".webm").to_owned())
            .path(path.clone())
            .await;

        if let Err(error) = updated {
            let _ = move_on_disks(&config.video_disks, &path, &previous_path).await;

            return Err(error.into());
        }

        Ok(video.id)
    }

    pub async fn delete(video: Video, user: &User) -> Result<(), AppError> {
        user.authorize(VideoPolicy::delete, &video).await?;

        let tx = laravel::db::begin().await?;

        let script = VideoScript::query()
            .filter(VideoScript::video_id.eq(video.id))
            .first()
            .await?;

        if let Some(script) = script {
            script.delete().await?;
        }

        video.delete().await?;

        tx.commit().await?;

        Ok(())
    }
}
