use laravel::console::{Console, command};
use laravel::db;

/// Synchronizes tracks for the entry entity
#[command("entry:sync-tracks-count")]
pub async fn sync_tracks_count(console: &mut Console) -> laravel::Result<()> {
    db::query!(
        "
        UPDATE entries
        LEFT JOIN (
            SELECT
                entry_id,
                COUNT(*) AS total
            FROM playlist_tracks
            GROUP BY entry_id
        ) AS track_counts
            ON track_counts.entry_id = entries.entry_id
        SET entries.tracks_count = COALESCE(track_counts.total, 0)
    "
    )
    .update()
    .await?;

    console.success("Tracks count for entries synced successfully");

    Ok(())
}
