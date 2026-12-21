use laravel::console::{Console, command};
use laravel::db;

/// Synchronizes likes for the entry entity
#[command("entry:sync-favorites-count")]
pub async fn sync_favorites_count(console: &mut Console) -> laravel::Result<()> {
    db::query!(
        "
        UPDATE entries
        LEFT JOIN (
            SELECT
                favoriteable_id,
                COUNT(*) AS total
            FROM favorites
            WHERE favoriteable_type = 'entry'
            GROUP BY favoriteable_id
        ) AS favorite_counts
            ON favorite_counts.favoriteable_id = entries.entry_id
        SET entries.favorites_count = COALESCE(favorite_counts.total, 0)
    "
    )
    .update()
    .await?;

    console.success("Favorites count for entries synced successfully");

    Ok(())
}
