use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("theme_staff").await? {
        return Ok(());
    }

    tx.schema()
        .create("theme_staff", |table| {
            table.id();

            table.big_integer("theme_id").unsigned();
            table.foreign("theme_id").references("themes", "theme_id").cascade_on_delete();

            table.big_integer("artist_id").unsigned();
            table.foreign("artist_id").references("artists", "artist_id").cascade_on_delete();

            table.string("role");
            table.string("alias").nullable();
            table.integer("relevance").default(1);

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.unique(["theme_id", "artist_id", "role"]).name("unique_theme_staff");
        })
        .await
}
