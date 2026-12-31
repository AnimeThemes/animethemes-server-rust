use laravel::console::{Console, command};

use crate::actions::storage::dump::{self, DumpGroup};

/// Produces sanitized database dump, targeting admin-related tables for backup purposes
#[command("db:dump-admin")]
pub async fn admin(console: &mut Console) -> laravel::Result<()> {
    create(&dump::ADMIN, console).await
}

/// Produces sanitized database dump, targeting auth-related tables for backup purposes
#[command("db:dump-auth")]
pub async fn auth(console: &mut Console) -> laravel::Result<()> {
    create(&dump::AUTH, console).await
}

/// Produces sanitized database dump, targeting content-related tables for backup purposes
#[command("db:dump-content")]
pub async fn content(console: &mut Console) -> laravel::Result<()> {
    create(&dump::CONTENT, console).await
}

/// Produces sanitized database dump, targeting document-related tables for backup purposes
#[command("db:dump-document")]
pub async fn document(console: &mut Console) -> laravel::Result<()> {
    create(&dump::DOCUMENT, console).await
}

/// Produces sanitized database dump, targeting list-related tables for backup purposes
#[command("db:dump-list")]
pub async fn list(console: &mut Console) -> laravel::Result<()> {
    create(&dump::LIST, console).await
}

/// Produces sanitized database dump, targeting submission-related tables for backup purposes
#[command("db:dump-submission")]
pub async fn submission(console: &mut Console) -> laravel::Result<()> {
    create(&dump::SUBMISSION, console).await
}

async fn create(group: &DumpGroup, console: &mut Console) -> laravel::Result<()> {
    let path = dump::create(group).await?;

    console.success(format!("Created database dump {path}"));

    Ok(())
}

/// Delete database dumps that are one week old
#[command("db:prune")]
pub async fn prune(console: &mut Console) -> laravel::Result<()> {
    let deleted = dump::prune().await?;

    console.success(format!("Deleted {deleted} expired database dumps"));

    Ok(())
}
