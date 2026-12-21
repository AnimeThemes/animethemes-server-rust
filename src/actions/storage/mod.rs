use std::path::{Path, PathBuf};

use async_graphql::{Context, Upload};
use futures_util::TryStreamExt;
use laravel::process::Process;
use laravel::storage::{self, Bytes};
use laravel::time::ToSpan;
use laravel::validation::InvalidInput;
use serde_json::Value;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::AppError;

pub const MEGABYTE: u64 = 1024 * 1024;

pub fn invalid(field: &str, message: impl Into<String>) -> AppError {
    AppError::Validation(InvalidInput::new().with(field, message))
}

pub struct TemporaryFile {
    directory: PathBuf,
    pub path: PathBuf,
    pub client_name: String,
    pub size: u64,
}

impl TemporaryFile {
    pub async fn receive(ctx: &Context<'_>, upload: &Upload, field: &str, max_size: u64) -> Result<Self, AppError> {
        let value = upload.value(ctx).map_err(AppError::internal)?;

        let size = value.content.metadata().map_err(AppError::internal)?.len();

        if size == 0 {
            return Err(invalid(field, "The file must not be empty."));
        }

        if size > max_size {
            return Err(invalid(
                field,
                format!("The file must not be greater than {} megabytes.", max_size / MEGABYTE),
            ));
        }

        let directory = std::env::temp_dir()
            .join("animethemes-uploads")
            .join(laravel::str::random(32));

        tokio::fs::create_dir_all(&directory)
            .await
            .map_err(AppError::internal)?;

        let file = Self {
            path: directory.join("upload"),
            directory,
            client_name: value.filename.clone(),
            size,
        };

        let mut source = tokio::fs::File::from_std(value.content);
        let mut target = tokio::fs::File::create(&file.path).await.map_err(AppError::internal)?;

        tokio::io::copy(&mut source, &mut target)
            .await
            .map_err(AppError::internal)?;

        Ok(file)
    }

    pub async fn download(disk: &str, path: &str, limit: u64) -> Result<Self, AppError> {
        let directory = std::env::temp_dir()
            .join("animethemes-uploads")
            .join(laravel::str::random(32));

        tokio::fs::create_dir_all(&directory)
            .await
            .map_err(AppError::internal)?;

        let read = storage::disk(disk)?.read_stream(path).await?;

        if read.metadata.size > limit {
            return Err(AppError::internal(laravel::Error::msg(format!(
                "The file '{path}' is larger than {limit} bytes"
            ))));
        }

        let file = Self {
            path: directory.join("upload"),
            directory,
            client_name: basename(path).to_owned(),
            size: read.metadata.size,
        };

        let mut target = tokio::fs::File::create(&file.path).await.map_err(AppError::internal)?;
        let mut stream = read.stream;

        while let Some(chunk) = stream.try_next().await? {
            target.write_all(&chunk).await.map_err(AppError::internal)?;
        }

        target.flush().await.map_err(AppError::internal)?;

        Ok(file)
    }

    pub fn basename(&self, extension: &str) -> Result<String, AppError> {
        media_name(&self.client_name, extension).map_err(|_| invalid("file", "The file name is invalid."))
    }

    pub fn sibling(&self, name: &str) -> PathBuf {
        self.directory.join(name)
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

pub fn basename(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn dirname(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(directory, _)| directory)
}

pub fn join(directory: &str, name: &str) -> String {
    let directory = directory.trim_matches('/');

    if directory.is_empty() {
        name.to_owned()
    } else {
        format!("{directory}/{name}")
    }
}

fn file_stream(file: tokio::fs::File) -> impl laravel::stream::Stream<Item = std::io::Result<Bytes>> + Send + 'static {
    let mut file = file;

    laravel::stream::try_stream! {
        let mut buffer = vec![0; 64 * 1024];

        loop {
            let count = file.read(&mut buffer).await?;

            if count == 0 {
                break;
            }

            yield Bytes::copy_from_slice(&buffer[..count]);
        }
    }
}

pub async fn put_file_to_disks(disks: &[String], path: &str, source: &Path) -> laravel::Result<()> {
    for disk in disks {
        let file = tokio::fs::File::open(source).await?;

        storage::disk(disk)?.write_stream(path, file_stream(file)).await?;
    }

    Ok(())
}

pub async fn delete_from_disks(disks: &[String], path: &str) -> laravel::Result<()> {
    for disk in disks {
        storage::disk(disk)?.delete(path).await?;
    }

    Ok(())
}

pub async fn ffprobe(source: &Path) -> laravel::Result<Value> {
    let result = Process::new([
        "ffprobe".as_ref(),
        "-v".as_ref(),
        "quiet".as_ref(),
        "-print_format".as_ref(),
        "json".as_ref(),
        "-show_streams".as_ref(),
        "-show_format".as_ref(),
        source.as_os_str(),
    ])
    .timeout(2.minutes())
    .run()
    .await?;

    if !result.successful() {
        return Err(laravel::Error::msg("The file could not be read."));
    }

    serde_json::from_str(&result.output()).map_err(|error| laravel::Error::msg(error.to_string()))
}

pub async fn ffmpeg(arguments: Vec<std::ffi::OsString>) -> laravel::Result<()> {
    let mut command: Vec<std::ffi::OsString> = vec!["ffmpeg".into(), "-v".into(), "error".into(), "-y".into()];

    command.extend(arguments);

    Process::new(command)
        .timeout(5.minutes())
        .run()
        .await?
        .ensure_successful()?;

    Ok(())
}

pub async fn extract_audio(video: &Path, output: &Path) -> laravel::Result<()> {
    ffmpeg(vec![
        "-i".into(),
        video.as_os_str().to_owned(),
        "-vn".into(),
        "-acodec".into(),
        "copy".into(),
        "-f".into(),
        "ogg".into(),
        output.as_os_str().to_owned(),
    ])
    .await
}

pub async fn move_on_disks(disks: &[String], from: &str, to: &str) -> laravel::Result<()> {
    for disk in disks {
        storage::disk(disk)?.move_to(from, to).await?;
    }

    Ok(())
}

fn media_name(name: &str, extension: &str) -> Result<String, ()> {
    let name = name.rsplit(['/', '\\']).next().unwrap_or_default().trim();

    let stem = Path::new(name)
        .file_stem()
        .map(|stem| stem.to_string_lossy().trim().to_owned())
        .unwrap_or_default();

    if stem.is_empty() || stem.starts_with('.') || stem.chars().any(char::is_control) {
        return Err(());
    }

    Ok(format!("{stem}.{extension}"))
}

pub fn validate_media_path(path: &str, extension: &str) -> Result<(String, String), AppError> {
    let path = path.trim().trim_matches('/');

    let directory = dirname(path).trim().trim_matches('/');

    let name = media_name(basename(path), extension).map_err(|_| invalid("path", "The file name is invalid."))?;

    if directory.is_empty() {
        return Ok((name.clone(), name));
    }

    Ok((join(&directory, &name), name))
}

pub fn first_stream_of<'a>(probe: &'a Value, codec_type: &str) -> Option<&'a Value> {
    probe["streams"]
        .as_array()?
        .iter()
        .find(|stream| stream["codec_type"].as_str() == Some(codec_type))
}
