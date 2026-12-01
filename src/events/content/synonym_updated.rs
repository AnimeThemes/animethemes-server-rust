use mod_events::Event;

use crate::entities::content::synonym;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct SynonymUpdated {
    pub old_synonym: synonym::Model,
    pub new_synonym: synonym::Model,
    pub user: Option<CurrentUser>,
}

impl Event for SynonymUpdated {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
