use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_column("submissions", "type").await? {
        return Ok(());
    }

    tx.schema()
        .alter("submissions", |table| {
            table.integer("type");
            table.index(["type", "status", "created_at"]);
        })
        .await?;

    tx.query("UPDATE submissions SET type = 0 WHERE anime_submission_id IS NOT NULL")
        .statement()
        .await?;

    tx.query("UPDATE submissions SET type = 1 WHERE artist_submission_id IS NOT NULL")
        .statement()
        .await?;

    Ok(())
}
