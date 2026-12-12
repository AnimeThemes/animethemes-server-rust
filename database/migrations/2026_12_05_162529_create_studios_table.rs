use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("studios").await? {
        return Ok(());
    }

    tx.schema()
        .create("studios", |table| {
            table.big_increments("studio_id");
            table.string("name");
            table.string("slug");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["created_at", "studio_id"]).name("cursor_index");
        })
        .await
}
