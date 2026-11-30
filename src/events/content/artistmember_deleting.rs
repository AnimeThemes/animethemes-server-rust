use mod_events::Event;

use crate::entities::content::artist_members;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct ArtistMemberDeleting {
    pub artistmember: artist_members::Model,
    pub user: Option<CurrentUser>,
}

impl Event for ArtistMemberDeleting {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
