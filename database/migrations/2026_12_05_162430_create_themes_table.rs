use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("themes").await? {
        return Ok(());
    }

    tx.schema()
        .create("themes", |table| {
            table.big_increments("theme_id");

            table.big_integer("anime_id").unsigned();
            table.foreign("anime_id").references("anime", "anime_id").cascade_on_delete();

            table.integer("type");
            table.integer("sequence").nullable();
            table.string("slug");

            table.big_integer("song_id").unsigned().nullable();
            table.foreign("song_id").references("songs", "song_id").null_on_delete();

            table.big_integer("group_id").unsigned().nullable();
            table.foreign("group_id").references("groups", "group_id").null_on_delete();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
