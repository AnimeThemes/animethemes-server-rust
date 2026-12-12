use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("anime_studio").await? {
        return Ok(());
    }

    tx.schema()
        .create("anime_studio", |table| {
            table.id();

            table.big_integer("anime_id").unsigned();
            table.foreign("anime_id").references("animes", "anime_id").cascade_on_delete();

            table.big_integer("studio_id").unsigned();
            table.foreign("studio_id").references("studios", "studio_id").cascade_on_delete();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
