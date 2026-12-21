use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("artists").await? {
        return Ok(());
    }

    tx.schema()
        .create("artists", |table| {
            table.big_increments("artist_id");
            table.string("name");
            table.string("name_native").nullable();
            table.string("information").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["created_at", "artist_id"]).name("cursor_index");
        })
        .await
}
