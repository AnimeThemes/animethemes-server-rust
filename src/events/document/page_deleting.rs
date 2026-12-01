use mod_events::Event;

use crate::entities::document::page;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct PageDeleting {
    pub page: page::Model,
    pub user: Option<CurrentUser>,
}

impl Event for PageDeleting {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
