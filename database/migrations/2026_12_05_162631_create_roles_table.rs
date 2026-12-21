use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("roles").await? {
        return Ok(());
    }

    tx.schema()
        .create("roles", |table| {
            table.id();
            table.string("name");
            table.string("guard_name");
            table.boolean("default").default(false);
            table.string("color").nullable();
            table.integer("priority").default(0);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.unique(["name", "guard_name"]).name("roles_name_guard_name_unique");
        })
        .await?;

    tx.schema()
        .create("user_roles", |table| {
            table.big_integer("role_id").unsigned();
            table.foreign("role_id").references("roles", "id").cascade_on_delete();

            // PHP Backwards Compatibility
            table.string("model_type").default("App\\Models\\Auth\\User");

            table.big_integer("user_id").unsigned();
            table.foreign("user_id").references("users", "id").cascade_on_delete();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.primary(["role_id", "model_type", "user_id"]);
        })
        .await
}
