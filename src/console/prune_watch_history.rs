use laravel::console::{Console, command};
use laravel::time::ToSpan;

use crate::models::user::WatchHistory;

/// Prune watch history for all users
#[command("prune:watch-history")]
pub async fn sync_favorites_count(console: &mut Console) -> laravel::Result<()> {
    WatchHistory::query()
        .filter(WatchHistory::created_at.lt(laravel::now() - 1.weeks()))
        .delete()
        .await?;

    console.success("Watch history pruned successfully");

    Ok(())
}
