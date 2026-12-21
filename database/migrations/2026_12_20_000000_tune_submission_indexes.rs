use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_index("submission_anime", ["user_id", "created_at"]).await? {
        tx.schema()
            .alter("submission_anime", |table| {
                table.index(["user_id", "created_at"]);
            })
            .await?;
    }

    if !tx.schema().has_index("submission_anime", ["status", "created_at"]).await? {
        tx.schema()
            .alter("submission_anime", |table| {
                table.index(["status", "created_at"]);
            })
            .await?;
    }

    if tx.schema().has_index("submission_anime", "submission_anime_user_id_index").await? {
        tx.schema()
            .alter("submission_anime", |table| {
                table.drop_index("submission_anime_user_id_index");
            })
            .await?;
    }

    if tx.schema().has_index("submission_anime", "submission_anime_status_index").await? {
        tx.schema()
            .alter("submission_anime", |table| {
                table.drop_index("submission_anime_status_index");
            })
            .await?;
    }

    if tx
        .schema()
        .has_index(
            "submission_anime_comparison",
            "submission_anime_comparison_submission_anime_id_index",
        )
        .await?
    {
        tx.schema()
            .alter("submission_anime_comparison", |table| {
                table.drop_index("submission_anime_comparison_submission_anime_id_index");
            })
            .await?;
    }

    if tx
        .schema()
        .has_index("submission_anime_edge", "submission_anime_edge_comparison_id_index")
        .await?
    {
        tx.schema()
            .alter("submission_anime_edge", |table| {
                table.drop_index("submission_anime_edge_comparison_id_index");
            })
            .await?;
    }

    Ok(())
}
