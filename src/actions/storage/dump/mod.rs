mod groups;
mod mysql;

use futures_util::TryStreamExt;
pub use groups::{ADMIN, AUTH, CONTENT, DOCUMENT, DumpGroup, LIST, SUBMISSION};
use laravel::storage;
use laravel::time::ToSpan;

use super::file_stream;
use crate::config::media::MediaConfig;
use crate::models::admin::Dump;

pub async fn create(group: &DumpGroup) -> laravel::Result<String> {
    let disk = storage::disk(&laravel::config().section::<MediaConfig>().dump_disk)?;

    let path = format!(
        "animethemes-db-dump-{}-{}.sql",
        group.name,
        laravel::now().timestamp().as_millisecond()
    );

    let dump = tempfile::NamedTempFile::new()?;

    mysql::write(group, dump.path()).await?;

    if dump.as_file().metadata()?.len() == 0 {
        return Err(laravel::Error::msg("mysqldump produced an empty file"));
    }

    let file = tokio::fs::File::open(dump.path()).await?;

    disk.write_stream(&path, file_stream(file)).await?;

    if let Err(error) = Dump::create().path(path.clone()).await {
        if let Err(cleanup_error) = disk.delete(&path).await {
            tracing::error!(%path, %cleanup_error, "Could not remove unregistered database dump");
        }

        return Err(error);
    }

    Ok(path)
}

pub async fn prune() -> laravel::Result<usize> {
    let disk = storage::disk(&laravel::config().section::<MediaConfig>().dump_disk)?;

    let mut expired = Dump::query()
        .filter(Dump::created_at.le(laravel::now() - 1.weeks()))
        .chunk_by_id(100);

    let mut deleted = 0;

    while let Some(dumps) = expired.try_next().await? {
        for dump in dumps {
            disk.delete(&dump.path).await?;

            dump.delete().await?;

            deleted += 1;
        }
    }

    Ok(deleted)
}
