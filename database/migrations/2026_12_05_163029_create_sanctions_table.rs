use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("sanctions").await? {
        return Ok(());
    }

    tx.schema()
        .create("sanctions", |table| {
            table.id();
            table.string("name");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.unique("name").name("sanctions_name_unique");
        })
        .await?;

    tx.schema()
        .create("user_sanctions", |table| {
            table.big_integer("user_id").unsigned().nullable();
            table.foreign("user_id").references("users", "id").null_on_delete();

            table.big_integer("sanction_id").unsigned().nullable();
            table.foreign("sanction_id").references("sanctions", "id").null_on_delete();

            table.big_integer("moderator_id").unsigned().nullable();
            table.foreign("moderator_id").references("users", "id").null_on_delete();

            table.timestamp("expires_at").nullable();
            table.text("reason").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["user_id", "sanction_id"]).name("user_sanctions_user_id_sanction_id_index");
            table.index("moderator_id").name("user_sanctions_moderator_id_index");
        })
        .await
}
