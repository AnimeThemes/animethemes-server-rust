use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("audios").await? {
        return Ok(());
    }

    tx.schema()
        .create("audios", |table| {
            table.big_increments("audio_id");
            table.string("basename");
            table.string("filename");
            table.string("path");
            table.integer("size");
            table.string("mimetype");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await?;

    tx.schema()
        .alter("videos", |table| {
            table.big_integer("audio_id").nullable();
            table.foreign("audio_id").references("audios", "audio_id").null_on_delete();
        })
        .await
}
