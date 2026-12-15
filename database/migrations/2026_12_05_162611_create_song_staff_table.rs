use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("song_staff").await? {
        return Ok(());
    }

    tx.schema()
        .create("song_staff", |table| {
            table.id();

            table.big_integer("song_id").unsigned();
            table.foreign("song_id").references("songs", "song_id").cascade_on_delete();

            table.big_integer("artist_id").unsigned();
            table.foreign("artist_id").references("artists", "artist_id").cascade_on_delete();

            table.big_integer("member_id").unsigned().nullable();
            table.foreign("member_id").references("artists", "artist_id").cascade_on_delete();

            table.string("role");
            table.string("alias").nullable();
            table.string("as").nullable();
            table.string("member_alias").nullable();
            table.string("member_as").nullable();
            table.integer("relevance").default(1);

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.unique(["song_id", "artist_id", "member_id", "role"]).name("unique_song_staff");
        })
        .await
}
