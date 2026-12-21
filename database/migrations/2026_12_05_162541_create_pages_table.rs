use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("pages").await? {
        return Ok(());
    }

    tx.schema()
        .create("pages", |table| {
            table.big_increments("page_id");
            table.string("name");
            table.string("slug");
            table.medium_text("body");

            table.big_integer("previous_id").unsigned().nullable();
            table.foreign("previous_id").references("pages", "page_id").null_on_delete();

            table.big_integer("next_id").unsigned().nullable();
            table.foreign("next_id").references("pages", "page_id").null_on_delete();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
