use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("favorites").await? {
        return Ok(());
    }

    tx.schema()
        .create("favorites", |table| {
            table.id();

            table.big_integer("user_id").unsigned();
            table.foreign("user_id").references("users", "id");

            table.string("favoriteable_type");
            table.big_integer("favoriteable_id").unsigned();
            table.integer("position").default(1);
            
            table.timestamp("created_at").use_current();

            table.index(["favoriteable_type", "favoriteable_id", "user_id"]).name("favorites_index");
            table.unique(["favoriteable_type", "favoriteable_id", "user_id"]).name("unique_favorite");
        })
        .await
}
