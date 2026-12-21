use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("anime").await? {
        return Ok(());
    }

    tx.schema()
        .create("anime", |table| {
            table.big_increments("anime_id");
            table.string("title");
            table.string("title_english").nullable();
            table.string("title_native").nullable();
            table.string("slug");
            table.integer("year").nullable();
            table.char("start_date").length(8).nullable();
            table.char("end_date").length(8).nullable();
            table.integer("season").nullable();
            table.integer("format").nullable();
            table.text("synopsis").nullable();
            table.text("mod_notes").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["created_at", "anime_id"]).name("cursor_index");
        })
        .await
}
