use mod_events::Event;

use crate::entities::content::anime_studios;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct AnimeStudioUpdated {
    pub old_animestudio: anime_studios::Model,
    pub new_animestudio: anime_studios::Model,
    pub user: Option<CurrentUser>,
}

impl Event for AnimeStudioUpdated {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
