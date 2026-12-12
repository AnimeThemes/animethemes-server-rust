use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("entry_video").await? {
        return Ok(());
    }

    tx.schema()
        .create("entry_video", |table| {
            table.id();

            table.big_integer("entry_id").unsigned();
            table.foreign("entry_id").references("entries", "entry_id").cascade_on_delete();

            table.big_integer("video_id").unsigned();
            table.foreign("video_id").references("videos", "video_id").cascade_on_delete();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
