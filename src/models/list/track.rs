use laravel::db::Builder;
use laravel::model::{BelongsTo, Column, model};
use laravel::time::Timestamp;
use laravel_sortable::Sortable;

use crate::models::HasHashId;
use crate::models::content::{Entry, Video};
use crate::models::list::playlist::Playlist;

#[model(table = "playlist_tracks", hooks)]
pub struct Track {
    #[key]
    #[column("track_id")]
    pub id: u64,
    pub hashid: Option<String>,
    pub entry_id: Option<u64>,
    pub playlist_id: u64,
    #[default]
    pub position: i64,
    pub video_id: Option<u64>,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "playlist_id")]
    pub playlist: BelongsTo<Playlist>,

    #[belongs_to(foreign_key = "entry_id")]
    pub entry: BelongsTo<Option<Entry>>,

    #[belongs_to(foreign_key = "video_id")]
    pub video: BelongsTo<Option<Video>>,
}

impl Sortable for Track {
    fn order_column() -> Column<Self, i64> {
        Self::position
    }

    fn build_sort_query(model: &laravel_sortable::SortSubject<'_, Self>) -> Builder<Self> {
        let playlist_id = model.get(Self::playlist_id).copied().unwrap_or_default();

        Self::query().filter(Self::playlist_id.eq(playlist_id))
    }
}

laravel_sortable::sortable_hooks!(Track);

impl HasHashId for Track {
    fn hashids(&self) -> Vec<u64> {
        vec![self.playlist_id, self.id]
    }

    async fn update_hashid(&self) -> laravel::Result<()> {
        Track::query()
            .filter(Track::id.eq(self.id))
            .update()
            .hashid(Some(self.encode_hashid()))
            .await?;

        Ok(())
    }
}
