use crate::AppError;
use crate::models::auth::User;
use crate::models::list::Playlist;

pub struct DeletePlaylistAction;

impl DeletePlaylistAction {
    pub async fn delete(playlist: Playlist, _user: &User) -> Result<bool, AppError> {
        playlist.delete().await?;

        Ok(true)
    }
}
