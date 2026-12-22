use laravel::db::Transaction;

const DRAFTS: [&str; 11] = [
    "draft_anime",
    "draft_artist",
    "draft_songs",
    "draft_groups",
    "draft_themes",
    "draft_entries",
    "draft_resources",
    "draft_synonyms",
    "draft_series",
    "draft_studios",
    "draft_images",
];

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    for table in DRAFTS {
        if !tx.schema().has_column(table, "submission_id").await? {
            tx.schema()
                .alter(table, |table| {
                    table.big_integer("submission_id").unsigned().after("id");
                    table.foreign("submission_id").references("submissions", "id").cascade_on_delete();
                })
                .await?;
        }
    }

    Ok(())
}
