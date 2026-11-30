use mod_events::Event;

use crate::entities::content::themegroup;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct ThemeGroupUpdated {
    pub old_group: themegroup::Model,
    pub new_group: themegroup::Model,
    pub user: Option<CurrentUser>,
}

impl Event for ThemeGroupUpdated {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
