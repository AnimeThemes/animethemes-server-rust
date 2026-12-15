use laravel::db::{Transaction};

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("playlists").await? {
        return Ok(());
    }

    tx.schema()
        .create("playlists", |table| {
            table.big_increments("playlist_id");
            table.string("name");
            table.string("hashid").nullable();
            table.integer("visibility");
            table.text("description").nullable();
            table.big_integer("user_id").unsigned();
            table.foreign("user_id").references("users", "id").cascade_on_delete();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
