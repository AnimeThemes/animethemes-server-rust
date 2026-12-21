use std::collections::HashMap;

use crate::AppError;
use crate::actions::entities::content::audio::AUDIO_MIMETYPE;
use crate::actions::entities::content::video::MAX_VIDEO_SIZE;
use crate::actions::storage::{
    TemporaryFile, basename, dirname, extract_audio, join, move_on_disks, put_file_to_disks,
};
use crate::config::media::MediaConfig;
use crate::events::storage::StoredFileOrphaned;
use crate::models::content::{Audio, Entry, EntryVideo, Theme, Video};

pub struct BackfillAudioAction {
    pub video: Video,
    pub derive_source_video: bool,
    pub overwrite_audio: bool,
    pub replace_related_audio: bool,
}

impl BackfillAudioAction {
    pub async fn handle(mut self) -> Result<(), AppError> {
        if self.video.audio_id.is_some() && !self.overwrite_audio {
            return Ok(());
        }

        let config = laravel::config().section::<MediaConfig>().clone();

        let source = if self.replace_related_audio {
            self.source_video(false).await?
        } else if self.derive_source_video {
            self.source_video(true).await?
        } else {
            Some(self.video.clone())
        };

        let Some(source) = source else {
            tracing::error!(video = self.video.basename, "Could not derive source video");

            return Ok(());
        };

        let mut audio = match source.audio_id {
            Some(id) => Audio::find(id).await?,
            None => None,
        };

        if self.replace_related_audio
            && let Some(related) = audio.as_mut()
        {
            self.move_related_audio(related, &config).await?;
        }

        if audio.is_none() {
            audio = Audio::query()
                .filter(Audio::path.eq(source.path.replace(".webm", ".ogg")))
                .first()
                .await?;
        }

        let audio = match audio {
            Some(audio) if !self.overwrite_audio && !self.replace_related_audio => audio,
            _ if self.replace_related_audio => Self::extract(&self.video, &config).await?,
            _ => Self::extract(&source, &config).await?,
        };

        if self.video.audio_id != Some(audio.id) {
            self.video.update().audio_id(Some(audio.id)).await?;
        }

        Ok(())
    }

    async fn source_video(&self, highest: bool) -> Result<Option<Video>, AppError> {
        let entry_ids: Vec<u64> = EntryVideo::query()
            .filter(EntryVideo::video_id.eq(self.video.id))
            .get()
            .await?
            .into_iter()
            .map(|pivot| pivot.entry_id)
            .collect();

        let mut theme_ids: Vec<u64> = Entry::query()
            .filter(Entry::id.is_in(entry_ids))
            .get()
            .await?
            .into_iter()
            .map(|entry| entry.theme_id)
            .collect();

        theme_ids.sort_unstable();
        theme_ids.dedup();

        let mut themes = Theme::query()
            .filter(Theme::id.is_in(theme_ids.clone()))
            .with(Theme::anime)
            .get()
            .await?;

        themes.sort_by_key(|theme| {
            (
                theme.anime.format.map(|format| format as i32),
                theme.anime.year,
                theme.anime.season.map(|season| season as i32),
                theme.anime.title.clone(),
            )
        });

        let mut entries = Entry::query().filter(Entry::theme_id.is_in(theme_ids)).get().await?;

        entries.sort_by_key(|entry| (entry.theme_id, entry.version, entry.id));

        let mut pivots = EntryVideo::query()
            .filter(EntryVideo::entry_id.is_in(entries.iter().map(|entry| entry.id).collect::<Vec<_>>()))
            .get()
            .await?;

        pivots.sort_by_key(|pivot| pivot.id);

        let videos: HashMap<u64, Video> = Video::query()
            .filter(Video::id.is_in(pivots.iter().map(|pivot| pivot.video_id).collect::<Vec<_>>()))
            .get()
            .await?
            .into_iter()
            .map(|video| (video.id, video))
            .collect();

        let mut best: Option<Video> = None;

        for theme in &themes {
            for entry in entries.iter().filter(|entry| entry.theme_id == theme.id) {
                for pivot in pivots.iter().filter(|pivot| pivot.entry_id == entry.id) {
                    let Some(video) = videos.get(&pivot.video_id) else {
                        continue;
                    };

                    let better = best.as_ref().is_none_or(|current| {
                        if highest {
                            video.priority() > current.priority()
                        } else {
                            video.priority() < current.priority()
                        }
                    });

                    if better {
                        best = Some(video.clone());
                    }
                }
            }
        }

        Ok(best)
    }

    async fn move_related_audio(&self, audio: &mut Audio, config: &MediaConfig) -> Result<(), AppError> {
        let path = self.video.path.replace(".webm", ".ogg");

        let name = basename(&path).to_owned();

        if audio.path == path {
            return Ok(());
        }

        let taken = Audio::query()
            .filter(Audio::basename.eq(name.as_str()))
            .filter(Audio::id.ne(audio.id))
            .exists()
            .await?;

        if taken {
            return Ok(());
        }

        move_on_disks(&config.audio_disks, &audio.path, &path).await?;

        audio
            .update()
            .basename(name.clone())
            .filename(name.trim_end_matches(".ogg").to_owned())
            .path(path)
            .await?;

        Ok(())
    }

    async fn extract(video: &Video, config: &MediaConfig) -> Result<Audio, AppError> {
        let disk = config.video_disks[0].as_str();

        let file = TemporaryFile::download(disk, &video.path, MAX_VIDEO_SIZE * 2).await?;

        let name = video.basename.replace(".webm", ".ogg");

        let output = file.sibling(&name);

        extract_audio(&file.path, &output).await?;

        let size = tokio::fs::metadata(&output).await.map_err(AppError::internal)?.len();
        let path = join(dirname(&video.path), &name);

        let previous_path = Audio::query()
            .filter(Audio::basename.eq(name.as_str()))
            .first()
            .await?
            .map(|audio| audio.path);

        put_file_to_disks(&config.audio_disks, &path, &output).await?;

        let audio = Audio::update_or_create(
            Audio::basename.eq(name.as_str()),
            Audio::create()
                .basename(name.clone())
                .filename(name.trim_end_matches(".ogg").to_owned())
                .path(path.clone())
                .mimetype(AUDIO_MIMETYPE.to_owned())
                .size(i32::try_from(size).unwrap_or(i32::MAX)),
        )
        .await?;

        if let Some(previous_path) = previous_path.filter(|previous| *previous != path) {
            StoredFileOrphaned {
                disks: config.audio_disks.clone(),
                path: previous_path,
            }
            .dispatch()
            .await?;
        }

        Ok(audio)
    }
}
