use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::graphql::types::{Sometimes, Timestamp};
use crate::models::admin::Announcement;
use crate::models::auth::User;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveAnnouncementInput")]
pub struct SaveAnnouncementInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id), min_length(1), max_length(65535))]
    pub content: Option<String>,

    #[validate(before(end_at))]
    pub start_at: Sometimes<Option<Timestamp>>,

    #[validate(after(start_at))]
    pub end_at: Sometimes<Option<Timestamp>>,
}

pub struct SaveAnnouncementAction;

impl SaveAnnouncementAction {
    pub async fn save(
        announcement: Option<Announcement>,
        mut input: SaveAnnouncementInput,
        _user: &User,
    ) -> Result<Announcement, AppError> {
        input.id = announcement.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = Announcement::create()
            .when_some(input.content, |b, v| b.content(v))
            .when_defined(input.start_at, |b, v| b.start_at(v.map(|t| t.0)))
            .when_defined(input.end_at, |b, v| b.end_at(v.map(|t| t.0)));

        let model = match announcement {
            Some(announcement) => Announcement::update_or_create(Announcement::id.eq(announcement.id), values).await?,
            None => values.await?,
        };

        Ok(model)
    }

    pub async fn delete(announcement: Announcement, _user: &User) -> Result<(), AppError> {
        announcement.delete().await?;

        Ok(())
    }
}
