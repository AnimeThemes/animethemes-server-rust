use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("playlist_tracks").await? {
        return Ok(());
    }

    tx.schema()
        .create("playlist_tracks", |table| {
            table.big_increments("track_id");
            table.string("hashid").nullable();

            table.big_integer("playlist_id").unsigned();
            table.foreign("playlist_id").references("playlists", "playlist_id").cascade_on_delete();

            table.big_integer("entry_id").unsigned().nullable();
            table.foreign("entry_id").references("entries", "entry_id").null_on_delete();

            table.big_integer("video_id").unsigned().nullable();
            table.foreign("video_id").references("videos", "video_id").null_on_delete();

            table.integer("position").default(1);

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index("position").name("playlist_tracks_position_index");
            table.index(["playlist_id", "position"]).name("playlist_tracks_playlist_id_position_index");
        })
        .await
}
