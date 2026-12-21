use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("images").await? {
        return Ok(());
    }

    tx.schema()
        .create("images", |table| {
            table.big_increments("image_id");
            table.string("imageable_type").nullable();
            table.integer("imageable_id").unsigned().nullable();
            table.string("path");
            table.integer("facet");
            table.integer("depth").default(1);
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["imageable_type", "imageable_id"]).name("images_imageable_index");
        })
        .await
}
