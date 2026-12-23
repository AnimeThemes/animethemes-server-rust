use laravel::model::{HasMany, Hooks, MorphMany, MorphRelation, model};
use laravel::time::Timestamp;

use crate::models::Nameable;
use crate::models::content::submissions::forget_targets;
use crate::models::content::{Resource, SongStaff, SubmissionChange, Theme};
use crate::search::documents::SongDocument;

#[model(table = "songs", hooks, searchable(document = SongDocument))]
pub struct Song {
    #[key]
    #[column("song_id")]
    pub id: u64,
    pub title: Option<String>,
    pub title_native: Option<String>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "song_id")]
    pub themes: HasMany<Theme>,

    #[morph_many(Resource::resourceable)]
    pub resources: MorphMany<Resource>,
}

#[model(table = "draft_songs")]
pub struct DraftSong {
    #[key]
    pub id: u64,
    pub submission_id: u64,
    pub title: Option<String>,
    pub title_native: Option<String>,
    #[default]
    pub created_at: Timestamp,

    #[has_many(foreign_key = "song_submission_id")]
    pub changes: HasMany<SubmissionChange>,
}

impl Nameable for Song {
    fn label(&self) -> &'static str {
        "Song"
    }

    async fn get_name(&mut self) -> laravel::Result<String> {
        Ok(self.title.clone().unwrap_or_else(|| self.id.to_string()))
    }
}

impl Hooks for Song {
    async fn deleting(&self) -> laravel::Result<()> {
        forget_targets::<Song>([self.id]).await?;

        forget_targets::<SongStaff>(
            SongStaff::query()
                .filter(SongStaff::song_id.eq(self.id))
                .select_column(SongStaff::id),
        )
        .await?;
        for model in Resource::query().filter(Resource::resourceable.is(self)).get().await? {
            model.delete().await?;
        }

        Ok(())
    }
}
