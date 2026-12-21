use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("groups").await? {
        return Ok(());
    }

    tx.schema()
        .create("groups", |table| {
            table.big_increments("group_id");
            table.string("name");
            table.string("slug");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
