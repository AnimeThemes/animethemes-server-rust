use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_column("submission_anime_comparison", "theme_staff_id").await? {
        tx.schema()
            .alter("submission_anime_comparison", |table| {
                table.big_integer("theme_staff_id").unsigned().nullable();
                table.foreign("theme_staff_id").references("theme_staff", "id").null_on_delete();
            })
            .await?;
    }

    Ok(())
}
