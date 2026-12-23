use laravel::db::Transaction;
use laravel::db::schema::Blueprint;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("submissions").await? {
        return Ok(());
    }

    tx.schema()
        .create("submissions", |table| {
            table.id();
            table.big_integer("user_id").unsigned().nullable();
            table.foreign("user_id").references("users", "id").null_on_delete();
            table.big_integer("moderator_id").unsigned().nullable();
            table.foreign("moderator_id").references("users", "id").null_on_delete();
            table.nullable_morphs("subject");
            table.nullable_morphs("draft");
            table.text("sources");
            table.text("moderator_notes").nullable();
            table.integer("status");
            table.json("changed_fields").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            table.timestamp("finished_at").nullable();
            table.index(["user_id", "created_at"]);
            table.index(["moderator_id", "status"]);
            table.index(["status", "created_at"]);
            table.index(["draft_type", "status", "created_at"]);
            table.index(["subject_type", "subject_id", "status"]);
        })
        .await?;

    draft(tx, "draft_anime", |table| {
        table.string("title").nullable();
        table.string("title_english").nullable();
        table.string("title_native").nullable();
        table.string("slug").nullable();
        table.integer("year").nullable();
        table.integer("season").nullable();
        table.integer("format").nullable();
        table.text("synopsis").nullable();
    })
    .await?;

    draft(tx, "draft_artist", |table| {
        table.string("slug").nullable();
        table.string("name").nullable();
        table.string("name_native").nullable();
        table.text("information").nullable();
    })
    .await?;

    draft(tx, "draft_songs", |table| {
        table.string("title").nullable();
        table.string("title_native").nullable();
    })
    .await?;

    draft(tx, "draft_groups", |table| {
        table.string("name").nullable();
        table.string("slug").nullable();
    })
    .await?;

    draft(tx, "draft_themes", |table| {
        table.integer("type").nullable();
        table.integer("sequence").nullable();
        table.string("slug").nullable();
    })
    .await?;

    draft(tx, "draft_entries", |table| {
        table.string("episodes").nullable();
        table.text("notes").nullable();
        table.boolean("nsfw").nullable();
        table.boolean("spoiler").nullable();
        table.integer("version").nullable();
    })
    .await?;

    draft(tx, "draft_resources", |table| {
        table.integer("external_id").nullable();
        table.string("link").nullable();
        table.integer("site").nullable();
        table.string("as").nullable();
    })
    .await?;

    draft(tx, "draft_synonyms", |table| {
        table.string("language").nullable();
        table.string("text").nullable();
    })
    .await?;

    draft(tx, "draft_series", |table| {
        table.string("slug").nullable();
        table.string("title").nullable();
    })
    .await?;

    draft(tx, "draft_studios", |table| {
        table.string("slug").nullable();
        table.string("name").nullable();
    })
    .await?;

    draft(tx, "draft_images", |table| {
        table.integer("facet").nullable();
        table.string("path").nullable();
        table.string("mimetype").nullable();
    })
    .await?;

    tx.schema()
        .create("submission_changes", |table| {
            table.id();
            
            table.big_integer("submission_id").unsigned();
            table.foreign("submission_id").references("submissions", "id").cascade_on_delete();
            
            table.big_integer("parent_id").unsigned().nullable();
            table.foreign("parent_id").references("submission_changes", "id").null_on_delete();
            
            table.integer("status").default(0);
            
            table.string("target_type");
            table.big_integer("target_id").unsigned().nullable();
            
            table.big_integer("theme_id").unsigned().nullable();
            table.foreign("theme_id").references("themes", "theme_id").null_on_delete();
            
            table.big_integer("entry_id").unsigned().nullable();
            table.foreign("entry_id").references("entries", "entry_id").null_on_delete();
            
            table.big_integer("anime_submission_id").unsigned().nullable();
            table.foreign("anime_submission_id").references("draft_anime", "id").null_on_delete();
            
            table.big_integer("theme_submission_id").unsigned().nullable();
            table.foreign("theme_submission_id").references("draft_themes", "id").null_on_delete();
            
            table.big_integer("entry_submission_id").unsigned().nullable();
            table.foreign("entry_submission_id").references("draft_entries", "id").null_on_delete();
            
            table.big_integer("resource_submission_id").unsigned().nullable();
            table.foreign("resource_submission_id").references("draft_resources", "id").null_on_delete();
            
            table.big_integer("synonym_submission_id").unsigned().nullable();
            table.foreign("synonym_submission_id").references("draft_synonyms", "id").null_on_delete();
            
            table.big_integer("image_submission_id").unsigned().nullable();
            table.foreign("image_submission_id").references("draft_images", "id").null_on_delete();
            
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
            table.timestamp("created_at").use_current();
            table.index(["submission_id", "target_type"]);
            table.index(["target_type", "target_id"]);
        })
        .await?;

    Ok(())
}

async fn draft(tx: &mut Transaction<'_>, name: &str, columns: impl FnOnce(&mut Blueprint)) -> laravel::Result<()> {
    tx.schema()
        .create(name, |table| {
            table.id();
            table.big_integer("submission_id").unsigned();
            table.foreign("submission_id").references("submissions", "id").cascade_on_delete();
            columns(table);
            table.timestamp("created_at").use_current();
        })
        .await
}
