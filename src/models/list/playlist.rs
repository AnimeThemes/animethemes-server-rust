use laravel::db::Condition;
use laravel::model::{BelongsTo, HasMany, model};
use laravel::time::Timestamp;

use crate::enums::list::PlaylistVisibility;
use crate::models::HasHashId;
use crate::models::auth::User;
use crate::models::list::track::Track;
use crate::search::documents::PlaylistDocument;

#[model(table = "playlists", searchable(document = PlaylistDocument))]
pub struct Playlist {
    #[key]
    #[column("playlist_id")]
    pub id: u64,
    pub hashid: Option<String>,
    pub description: Option<String>,
    pub name: String,
    pub user_id: u64,
    pub visibility: PlaylistVisibility,
    #[default]
    pub created_at: Timestamp,
    #[default]
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,

    #[has_many(foreign_key = "playlist_id")]
    pub tracks: HasMany<Track>,
}

impl Playlist {
    pub fn public() -> Condition {
        Playlist::visibility.eq(PlaylistVisibility::Public)
    }
}

impl HasHashId for Playlist {
    fn hashids(&self) -> Vec<u64> {
        vec![self.user_id, self.id]
    }

    async fn update_hashid(&self) -> laravel::Result<()> {
        Playlist::query()
            .filter(Playlist::id.eq(self.id))
            .update()
            .hashid(Some(self.encode_hashid()))
            .await?;

        Ok(())
    }
}
