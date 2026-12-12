use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("synonyms").await? {
        return Ok(());
    }

    tx.schema()
        .create("synonyms", |table| {
            table.big_increments("synonym_id");
            table.string("synonymable_type");
            table.integer("synonymable_id").unsigned();
            table.string("language").nullable();
            table.string("text").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["synonymable_type", "synonymable_id"]).name("synonyms_synonymable_type_synonymable_id_index");
        })
        .await
}
