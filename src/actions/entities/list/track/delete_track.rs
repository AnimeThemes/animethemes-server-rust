use crate::AppError;
use crate::models::list::Track;

pub struct DeleteTrackAction {}

impl DeleteTrackAction {
    pub async fn delete(track: Track) -> Result<(), AppError> {
        track.delete().await?;

        Ok(())
    }
}
