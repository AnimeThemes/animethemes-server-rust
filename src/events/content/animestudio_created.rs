use mod_events::Event;

use crate::entities::content::anime_studios;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct AnimeStudioCreated {
    pub animestudio: anime_studios::Model,
    pub user: Option<CurrentUser>,
}

impl Event for AnimeStudioCreated {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
