use mod_events::Event;

use crate::entities::content::resource;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct ResourceDeleting {
    pub resource: resource::Model,
    pub user: Option<CurrentUser>,
}

impl Event for ResourceDeleting {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
