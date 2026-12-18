use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("submission_anime_comparison").await? {
        tx.schema()
            .create("submission_anime_comparison", |table| {
                table.id();
                table.big_integer("submission_anime_id").unsigned();
                table.foreign("submission_anime_id").references("submission_anime", "id").cascade_on_delete();

                table.string("type");

                table.big_integer("theme_id").unsigned().nullable();
                table.foreign("theme_id").references("themes", "theme_id").null_on_delete();

                table.big_integer("entry_id").unsigned().nullable();
                table.foreign("entry_id").references("entries", "entry_id").null_on_delete();
                
                table.big_integer("song_staff_id").unsigned().nullable();
                table.foreign("song_staff_id").references("song_staff", "id").null_on_delete();
                
                table.big_integer("anime_series_id").unsigned().nullable();
                table.foreign("anime_series_id").references("anime_series", "id").null_on_delete();
                
                table.big_integer("anime_studio_id").unsigned().nullable();
                table.foreign("anime_studio_id").references("anime_studio", "id").null_on_delete();
                
                table.big_integer("resource_id").unsigned().nullable();
                table.foreign("resource_id").references("resources", "resource_id").null_on_delete();
                
                table.big_integer("synonym_id").unsigned().nullable();
                table.foreign("synonym_id").references("synonyms", "synonym_id").null_on_delete();

                table.timestamp("created_at").use_current();

                table.index("submission_anime_id");
                table.index(["submission_anime_id", "type"]);
            })
            .await?;
    }

    if !tx.schema().has_table("submission_anime_edge").await? {
        tx.schema()
            .create("submission_anime_edge", |table| {
                table.id();

                table.big_integer("comparison_id").unsigned();
                table.foreign("comparison_id").references("submission_anime_comparison", "id").cascade_on_delete();

                table.big_integer("theme_submission_id").unsigned().nullable();
                table.foreign("theme_submission_id").references("draft_themes", "id").null_on_delete();

                table.big_integer("entry_submission_id").unsigned().nullable();
                table.foreign("entry_submission_id").references("draft_entries", "id").null_on_delete();

                table.big_integer("resource_submission_id").unsigned().nullable();
                table.foreign("resource_submission_id").references("draft_resources", "id").null_on_delete();

                table.big_integer("synonym_submission_id").unsigned().nullable();
                table.foreign("synonym_submission_id").references("draft_synonyms", "id").null_on_delete();

                table.big_integer("song_id").unsigned().nullable();
                table.foreign("song_id").references("songs", "song_id").null_on_delete();

                table.big_integer("song_submission_id").unsigned().nullable();
                table.foreign("song_submission_id").references("draft_songs", "id").null_on_delete();

                table.big_integer("group_id").unsigned().nullable();
                table.foreign("group_id").references("groups", "group_id").null_on_delete();

                table.big_integer("group_submission_id").unsigned().nullable();
                table.foreign("group_submission_id").references("draft_groups", "id").null_on_delete();

                table.big_integer("artist_id").unsigned().nullable();
                table.foreign("artist_id").references("artists", "artist_id").null_on_delete();

                table.big_integer("artist_submission_id").unsigned().nullable();
                table.foreign("artist_submission_id").references("draft_artist", "id").null_on_delete();

                table.big_integer("member_id").unsigned().nullable();
                table.foreign("member_id").references("artists", "artist_id").null_on_delete();

                table.big_integer("member_submission_id").unsigned().nullable();
                table.foreign("member_submission_id").references("draft_artist", "id").null_on_delete();

                table.big_integer("series_id").unsigned().nullable();
                table.foreign("series_id").references("series", "series_id").null_on_delete();

                table.big_integer("series_submission_id").unsigned().nullable();
                table.foreign("series_submission_id").references("draft_series", "id").null_on_delete();

                table.big_integer("studio_id").unsigned().nullable();
                table.foreign("studio_id").references("studios", "studio_id").null_on_delete();

                table.big_integer("studio_submission_id").unsigned().nullable();
                table.foreign("studio_submission_id").references("draft_studios", "id").null_on_delete();

                table.string("alias").nullable();
                table.string("as").nullable();
                table.string("member_alias").nullable();
                table.string("member_as").nullable();
                table.text("notes").nullable();
                table.string("role").nullable();
                table.big_integer("relevance").nullable();

                table.unique("comparison_id");
                table.index("comparison_id");
            })
            .await?;
    }

    Ok(())
}
