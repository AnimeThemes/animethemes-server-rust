use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("submission_anime").await? && !tx.schema().has_table("submissions").await? {
        tx.schema().rename("submission_anime", "submissions").await?;
    }

    if !tx.schema().has_column("submissions", "artist_id").await? {
        tx.schema()
            .alter("submissions", |table| {
                table.big_integer("artist_id").unsigned().nullable();
                table.foreign("artist_id").references("artists", "artist_id").null_on_delete();
                table.big_integer("artist_submission_id").unsigned().nullable();
                table.foreign("artist_submission_id").references("draft_artist", "id").null_on_delete();
                table.json("changed_fields").nullable();
                table.index(["artist_id", "status"]);
                table.index(["moderator_id", "status"]);
            })
            .await?;
    }

    if tx.schema().has_table("submission_anime_comparison").await?
        && !tx.schema().has_table("submission_comparisons").await?
    {
        tx.schema()
            .rename("submission_anime_comparison", "submission_comparisons")
            .await?;
    }

    if tx.schema().has_column("submission_comparisons", "submission_anime_id").await? {
        tx.schema()
            .alter("submission_comparisons", |table| {
                table.rename_column("submission_anime_id", "submission_id");
            })
            .await?;
    }

    if tx.schema().has_table("submission_anime_edge").await? && !tx.schema().has_table("submission_edges").await? {
        tx.schema().rename("submission_anime_edge", "submission_edges").await?;
    }

    Ok(())
}
