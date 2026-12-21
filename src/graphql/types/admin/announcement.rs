use async_graphql::SimpleObject;

use crate::models::admin::Announcement as AnnouncementModel;

/// Represents a site-wide message to be broadcasted on the homepage.
#[derive(SimpleObject)]
pub struct Announcement {
    /// The primary key of the resource
    pub id: u64,
    /// The announcement text
    pub content: String,
}

impl From<AnnouncementModel> for Announcement {
    fn from(model: AnnouncementModel) -> Self {
        Self {
            id: model.id,
            content: model.content,
        }
    }
}
