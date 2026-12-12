use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("watch_history").await? {
        return Ok(());
    }

    tx.schema()
        .create("watch_history", |table| {
            table.id();

            table.big_integer("entry_id").unsigned();
            table.foreign("entry_id").references("entries", "entry_id").cascade_on_delete();

            table.big_integer("video_id").unsigned();
            table.foreign("video_id").references("videos", "video_id").cascade_on_delete();

            table.big_integer("user_id").unsigned();
            table.foreign("user_id").references("users", "id").cascade_on_delete();

            table.timestamp("created_at").use_current();

            table.unique(["entry_id", "video_id", "user_id"]).name("unique_history");
        })
        .await
}
