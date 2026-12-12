use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("featured_themes").await? {
        return Ok(());
    }

    tx.schema()
        .create("featured_themes", |table| {
            table.big_increments("featured_theme_id");
            table.timestamp("start_at").nullable();
            table.timestamp("end_at").nullable();

            table.big_integer("user_id").unsigned().nullable();
            table.foreign("user_id").references("users", "id").null_on_delete();

            table.big_integer("entry_id").unsigned().nullable();
            table.foreign("entry_id").references("entries", "entry_id").null_on_delete();

            table.big_integer("video_id").unsigned().nullable();
            table.foreign("video_id").references("videos", "video_id").null_on_delete();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
