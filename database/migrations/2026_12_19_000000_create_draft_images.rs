use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("draft_images").await? {
        tx.schema()
            .create("draft_images", |table| {
                table.id();
                table.integer("facet").nullable();
                table.string("path").nullable();
                table.string("mimetype").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_column("submission_anime_comparison", "image_id").await? {
        tx.schema()
            .alter("submission_anime_comparison", |table| {
                table.big_integer("image_id").unsigned().nullable();
                table.foreign("image_id").references("images", "image_id").null_on_delete();
            })
            .await?;
    }

    if !tx.schema().has_column("submission_anime_edge", "image_submission_id").await? {
        tx.schema()
            .alter("submission_anime_edge", |table| {
                table.big_integer("image_submission_id").unsigned().nullable();
                table.foreign("image_submission_id").references("draft_images", "id").null_on_delete();
            })
            .await?;
    }

    Ok(())
}
