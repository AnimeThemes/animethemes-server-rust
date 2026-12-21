use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("entries").await? {
        return Ok(());
    }

    tx.schema()
        .create("entries", |table| {
            table.big_increments("entry_id");

            table.big_integer("theme_id").unsigned();
            table.foreign("theme_id").references("themes", "theme_id").cascade_on_delete();

            table.integer("version");
            table.string("episodes").nullable();
            table.boolean("nsfw").default(false);
            table.boolean("spoiler").default(false);
            table.text("notes").nullable();
            table.integer("favorites_count").default(0);
            table.integer("tracks_count").default(0);

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
