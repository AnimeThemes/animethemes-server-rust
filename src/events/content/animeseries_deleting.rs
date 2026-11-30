use mod_events::Event;

use crate::entities::content::anime_series;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct AnimeSeriesDeleting {
    pub animeseries: anime_series::Model,
    pub user: Option<CurrentUser>,
}

impl Event for AnimeSeriesDeleting {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
