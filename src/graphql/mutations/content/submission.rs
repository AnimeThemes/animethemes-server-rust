use async_graphql::{Context, Object, Result, ResultExt};
use laravel::auth::Auth;

use crate::AppError;
use crate::actions::entities::content::submissions::delete_change;
use crate::models::auth::User;

#[derive(Default)]
pub struct SubmissionMutation;

#[Object]
impl SubmissionMutation {
    async fn delete_submission_change(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        delete_change(id, &user).await.extend()?;

        Ok(true)
    }
}
