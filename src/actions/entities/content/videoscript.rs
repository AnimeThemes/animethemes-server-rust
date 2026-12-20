use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::storage::{
    MEGABYTE, TemporaryFile, dirname, invalid, join, move_on_disks, put_file_to_disks, validate_media_path,
};
use crate::config::media::MediaConfig;
use crate::events::storage::StoredFileOrphaned;
use crate::models::auth::User;
use crate::models::content::{Video, VideoScript};
use crate::policies::content::video::VideoPolicy;
use crate::policies::content::videoscript::VideoScriptPolicy;

pub const MAX_SCRIPT_SIZE: u64 = 2 * MEGABYTE;

#[derive(InputObject, Validate)]
#[graphql(name = "UploadScriptInput")]
pub struct UploadScriptInput {
    #[validate(exists(Video::id))]
    pub video_id: u64,
}

#[derive(InputObject, Validate)]
#[graphql(name = "MoveScriptInput")]
pub struct MoveScriptInput {
    #[validate(min_length(1), max_length(255))]
    pub path: String,
}

pub struct VideoScriptAction;

impl VideoScriptAction {
    pub async fn upload(file: TemporaryFile, input: UploadScriptInput, user: &User) -> Result<u64, AppError> {
        input.validate().await.map_err(AppError::from)?;

        let config = laravel::config().section::<MediaConfig>().clone();

        let video = Video::find_or_fail(input.video_id).await?;

        user.authorize(VideoPolicy::update, &video).await?;

        let name = std::path::Path::new(&file.client_name)
            .with_extension("txt")
            .to_string_lossy()
            .into_owned();

        let contents = tokio::fs::read(&file.path).await.map_err(AppError::internal)?;

        if std::str::from_utf8(&contents).is_err() {
            return Err(invalid("file", "The script must be a UTF-8 text file."));
        }

        let path = join(dirname(&video.path), &name);

        let taken = VideoScript::query()
            .filter(VideoScript::path.eq(path.as_str()))
            .filter(VideoScript::video_id.ne(video.id))
            .exists()
            .await?;

        if taken {
            return Err(invalid("file", "Another video already uses a script with this name."));
        }

        let previous_path = VideoScript::query()
            .filter(VideoScript::video_id.eq(video.id))
            .first()
            .await?
            .map(|script| script.path);

        put_file_to_disks(&[config.script_disk.clone()], &path, &file.path).await?;

        let tx = laravel::db::begin().await?;

        let script = VideoScript::update_or_create(
            VideoScript::video_id.eq(video.id),
            VideoScript::create().video_id(video.id).path(path.clone()),
        )
        .await?;

        if let Some(previous_path) = previous_path.filter(|previous| *previous != path) {
            StoredFileOrphaned {
                disks: vec![config.script_disk.clone()],
                path: previous_path,
            }
            .dispatch()
            .await?;
        }

        tx.commit().await?;

        Ok(script.id)
    }

    pub async fn move_to(mut script: VideoScript, input: MoveScriptInput, user: &User) -> Result<u64, AppError> {
        input.validate().await.map_err(AppError::from)?;

        user.authorize(VideoScriptPolicy::update, &script).await?;

        let config = laravel::config().section::<MediaConfig>().clone();

        let (path, _) = validate_media_path(&input.path, "txt")?;

        if path == script.path {
            return Ok(script.id);
        }

        let taken = VideoScript::query()
            .filter(VideoScript::path.eq(path.as_str()))
            .exists()
            .await?;

        if taken {
            return Err(invalid("path", "Another script already uses this path."));
        }

        let disks = vec![config.script_disk.clone()];
        let previous_path = script.path.clone();

        move_on_disks(&disks, &previous_path, &path).await?;

        if let Err(error) = script.update().path(path.clone()).await {
            let _ = move_on_disks(&disks, &path, &previous_path).await;

            return Err(error.into());
        }

        Ok(script.id)
    }

    pub async fn delete(script: VideoScript, user: &User) -> Result<(), AppError> {
        user.authorize(VideoScriptPolicy::delete, &script).await?;

        script.delete().await?;

        Ok(())
    }
}
