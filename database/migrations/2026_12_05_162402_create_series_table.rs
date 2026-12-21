use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("series").await? {
        return Ok(());
    }

    tx.schema()
        .create("series", |table| {
            table.big_increments("series_id");
            table.string("title");
            table.string("slug");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["created_at", "series_id"]).name("cursor_index");
        })
        .await
}
