use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("dumps").await? {
        return Ok(());
    }

    tx.schema()
        .create("dumps", |table| {
            table.big_increments("dump_id");
            table.string("path");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.index(["created_at"]);
        })
        .await
}
