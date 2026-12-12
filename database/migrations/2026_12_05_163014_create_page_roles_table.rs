use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("page_roles").await? {
        return Ok(());
    }

    tx.schema()
        .create("page_roles", |table| {
            table.id();

            table.big_integer("page_id").unsigned();
            table.foreign("page_id").references("pages", "page_id").cascade_on_delete();

            table.big_integer("role_id").unsigned();
            table.foreign("role_id").references("roles", "role_id").cascade_on_delete();

            table.integer("type");

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
