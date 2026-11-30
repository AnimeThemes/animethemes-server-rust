use mod_events::Event;

use crate::entities::content::anime_studios;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct AnimeStudioDeleting {
    pub animestudio: anime_studios::Model,
    pub user: Option<CurrentUser>,
}

impl Event for AnimeStudioDeleting {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
