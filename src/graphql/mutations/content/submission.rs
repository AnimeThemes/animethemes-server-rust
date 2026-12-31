use async_graphql::{Context, Object};
use laravel::auth::Auth;

use crate::actions::entities::content::submissions::{delete_change, review_change};
use crate::enums::SubmissionChangeStatus;
use crate::graphql::is_development;
use crate::models::auth::User;
use crate::{AppError, Result};

#[derive(Default)]
pub struct SubmissionMutation;

#[Object]
impl SubmissionMutation {
    #[graphql(visible = "is_development")]
    async fn delete_submission_change(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        delete_change(id, &user).await?;

        Ok(true)
    }

    #[graphql(visible = "is_development")]
    async fn review_submission_change(
        &self,
        ctx: &Context<'_>,
        id: u64,
        status: SubmissionChangeStatus,
    ) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)?;

        review_change(id, status, &user).await?;

        Ok(true)
    }
}
