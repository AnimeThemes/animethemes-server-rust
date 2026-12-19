use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if !tx.schema().has_table("draft_anime").await? {
        tx.schema()
            .create("draft_anime", |table| {
                table.id();
                table.string("title").nullable();
                table.string("title_english").nullable();
                table.string("title_native").nullable();
                table.string("slug").nullable();
                table.integer("year").nullable();
                table.integer("season").nullable();
                table.integer("format").nullable();
                table.text("synopsis").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("submission_anime").await? {
        tx.schema()
            .create("submission_anime", |table| {
                table.id();
                table.big_integer("user_id").unsigned().nullable();
                table.foreign("user_id").references("users", "id").null_on_delete();

                table.big_integer("moderator_id").unsigned().nullable();
                table.foreign("moderator_id").references("users", "id").null_on_delete();

                table.big_integer("anime_id").unsigned().nullable();
                table.foreign("anime_id").references("anime", "anime_id").null_on_delete();

                table.big_integer("anime_submission_id").unsigned().nullable();
                table.foreign("anime_submission_id").references("draft_anime", "id").null_on_delete();

                table.text("sources");
                table.text("moderator_notes").nullable();
                table.integer("status");

                table.timestamp("created_at").use_current();
                table.timestamp("updated_at").use_current();
                table.timestamp("finished_at").nullable();

                table.index("user_id");
                table.index(["user_id", "anime_id"]);
                table.index("moderator_id");
                table.index("status");
                table.index(["anime_id", "status"]);
            })
            .await?;
    }

    if !tx.schema().has_table("draft_songs").await? {
        tx.schema()
            .create("draft_songs", |table| {
                table.id();
                table.string("title").nullable();
                table.string("title_native").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("draft_groups").await? {
        tx.schema()
            .create("draft_groups", |table| {
                table.id();
                table.string("name").nullable();
                table.string("slug").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("draft_artist").await? {
        tx.schema()
            .create("draft_artist", |table| {
                table.id();
                table.string("slug").nullable();
                table.string("name").nullable();
                table.string("name_native").nullable();
                table.text("information").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("draft_themes").await? {
        tx.schema()
            .create("draft_themes", |table| {
                table.id();
                table.integer("type").nullable();
                table.integer("sequence").nullable();
                table.string("slug").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("draft_entries").await? {
        tx.schema()
            .create("draft_entries", |table| {
                table.id();
                table.string("episodes").nullable();
                table.text("notes").nullable();
                table.boolean("nsfw").nullable();
                table.boolean("spoiler").nullable();
                table.integer("version").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("draft_resources").await? {
        tx.schema()
            .create("draft_resources", |table| {
                table.id();
                table.integer("external_id").nullable();
                table.string("link").nullable();
                table.integer("site").nullable();
                table.string("as").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("draft_synonyms").await? {
        tx.schema()
            .create("draft_synonyms", |table| {
                table.id();
                table.string("language").nullable();
                table.string("text").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("draft_series").await? {
        tx.schema()
            .create("draft_series", |table| {
                table.id();
                table.string("slug").nullable();
                table.string("title").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    if !tx.schema().has_table("draft_studios").await? {
        tx.schema()
            .create("draft_studios", |table| {
                table.id();
                table.string("slug").nullable();
                table.string("name").nullable();
                table.timestamp("created_at").use_current();
            })
            .await?;
    }

    Ok(())
}
