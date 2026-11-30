use mod_events::Event;

use crate::entities::content::anime_series;
use crate::middlewares::current_user::CurrentUser;

#[derive(Debug, Clone)]
pub struct AnimeSeriesUpdated {
    pub old_animeseries: anime_series::Model,
    pub new_animeseries: anime_series::Model,
    pub user: Option<CurrentUser>,
}

impl Event for AnimeSeriesUpdated {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
