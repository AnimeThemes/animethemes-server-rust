use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_column("submission_anime_comparison", "artist_member_id").await? {
        tx.schema()
            .alter("submission_anime_comparison", |table| {
                table.big_integer("artist_member_id").unsigned().nullable();
                table.foreign("artist_member_id").references("artist_member", "id").null_on_delete();
            })
            .await?;
    }

    Ok(())
}
