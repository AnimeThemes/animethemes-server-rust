use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("ratings").await? {
        return Ok(());
    }

    tx.schema()
        .create("ratings", |table| {
            table.id();

            table.big_integer("entry_id").unsigned();
            table.foreign("entry_id").references("entries", "entry_id").cascade_on_delete();

            table.big_integer("user_id").unsigned();
            table.foreign("user_id").references("users", "user_id").cascade_on_delete();

            table.float("score");
            
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["entry_id", "user_id"]).name("ratings_index");
            table.index("score").name("score_index");
            table.unique(["entry_id", "user_id"]).name("unique_rating");
        })
        .await
}
