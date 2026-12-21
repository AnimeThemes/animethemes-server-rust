use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("videos").await? {
        return Ok(());
    }

    tx.schema()
        .create("videos", |table| {
            table.big_increments("video_id");
            table.string("basename");
            table.string("filename");
            table.string("path");
            table.string("mimetype");
            table.integer("resolution").nullable();
            table.boolean("nc").default(false);
            table.boolean("subbed").default(false);
            table.boolean("lyrics").default(false);
            table.boolean("uncen").default(false);
            table.integer("overlap");
            table.integer("source").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
