use mod_events::Event;

use crate::entities::content::resource;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct ResourceUpdated {
    pub old_resource: resource::Model,
    pub new_resource: resource::Model,
    pub user: Option<CurrentUser>,
}

impl Event for ResourceUpdated {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
