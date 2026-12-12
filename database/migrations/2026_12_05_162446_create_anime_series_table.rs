use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("anime_series").await? {
        return Ok(());
    }

    tx.schema()
        .create("anime_series", |table| {
            table.id();

            table.big_integer("anime_id").unsigned();
            table.foreign("anime_id").references("anime", "anime_id").cascade_on_delete();

            table.big_integer("series_id").unsigned();
            table.foreign("series_id").references("series", "series_id").cascade_on_delete();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
