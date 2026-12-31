use async_graphql::{Context, Object};
use laravel::auth::{Auth, Authorizable};

use crate::actions::entities::admin::announcement::{SaveAnnouncementAction, SaveAnnouncementInput};
use crate::graphql::is_development;
use crate::graphql::types::admin::announcement::Announcement;
use crate::models::admin::Announcement as AnnouncementModel;
use crate::models::auth::User;
use crate::policies::admin::announcement::AnnouncementPolicy;
use crate::{AppError, Result};

#[derive(Default)]
pub struct AnnouncementMutation;

#[Object]
impl AnnouncementMutation {
    #[graphql(visible = "is_development")]
    async fn save_announcement(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveAnnouncementInput,
    ) -> Result<Announcement> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let model = if let Some(id) = id {
            Some(AnnouncementModel::query().find(id).await?.ok_or(AppError::NotFound)?)
        } else {
            None
        };

        if let Some(announcement) = &model {
            user.authorize(AnnouncementPolicy::update, &announcement).await?;
        } else {
            user.authorize(AnnouncementPolicy::create, ()).await?;
        }

        let announcement = SaveAnnouncementAction::save(model, input, &user).await?;

        Ok(announcement.into())
    }

    #[graphql(visible = "is_development")]
    async fn delete_announcement(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        let announcement = AnnouncementModel::query().find(id).await?.ok_or(AppError::NotFound)?;

        user.authorize(AnnouncementPolicy::delete, &announcement).await?;

        SaveAnnouncementAction::delete(announcement, &user).await?;

        Ok(true)
    }
}
