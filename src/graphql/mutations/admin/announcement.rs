use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::{Auth, Authorizable};

use crate::AppError;
use crate::actions::entities::admin::announcement::{SaveAnnouncementAction, SaveAnnouncementInput};
use crate::graphql::types::admin::announcement::Announcement;
use crate::models::admin::Announcement as AnnouncementModel;
use crate::models::auth::User;
use crate::policies::admin::announcement::AnnouncementPolicy;

#[derive(Default)]
pub struct AnnouncementMutation;

#[Object]
impl AnnouncementMutation {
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
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let model = if let Some(id) = id {
            Some(
                AnnouncementModel::query()
                    .find(id)
                    .await?
                    .ok_or(AppError::NotFound)
                    .extend()?,
            )
        } else {
            None
        };

        if let Some(announcement) = &model {
            user.authorize(AnnouncementPolicy::update, &announcement)
                .await
                .map_err(AppError::from)
                .extend()?;
        } else {
            user.authorize(AnnouncementPolicy::create, ())
                .await
                .map_err(AppError::from)
                .extend()?;
        }

        let announcement = SaveAnnouncementAction::save(model, input, &user).await.extend()?;

        Ok(announcement.into())
    }

    async fn delete_announcement(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let announcement = AnnouncementModel::query()
            .find(id)
            .await?
            .ok_or(AppError::NotFound)
            .extend()?;

        user.authorize(AnnouncementPolicy::delete, &announcement)
            .await
            .map_err(AppError::from)
            .extend()?;

        SaveAnnouncementAction::delete(announcement, &user).await.extend()?;

        Ok(true)
    }
}
