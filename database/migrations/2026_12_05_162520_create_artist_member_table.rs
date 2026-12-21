use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("artist_member").await? {
        return Ok(());
    }

    tx.schema()
        .create("artist_member", |table| {
            table.id();

            table.big_integer("artist_id").unsigned();
            table.foreign("artist_id").references("artists", "artist_id").cascade_on_delete();

            table.big_integer("member_id").unsigned();
            table.foreign("member_id").references("artists", "artist_id").cascade_on_delete();

            table.string("alias").nullable();
            table.string("as").nullable();
            table.integer("relevance").default(1);
            table.string("notes").nullable();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
