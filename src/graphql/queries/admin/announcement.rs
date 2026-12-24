use async_graphql::{Context, Object};

use crate::Result;
use crate::graphql::types::admin::announcement::Announcement;
use crate::models::admin::Announcement as AnnouncementModel;

#[derive(Default)]
pub struct AnnouncementQuery;

#[Object]
impl AnnouncementQuery {
    async fn current_announcements(&self, _ctx: &Context<'_>) -> Result<Vec<Announcement>> {
        let query = AnnouncementModel::query().filter(AnnouncementModel::current());

        let result = query.get().await?;

        Ok(result.into_iter().map(Into::into).collect())
    }
}
