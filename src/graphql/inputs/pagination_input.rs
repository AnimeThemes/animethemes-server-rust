use async_graphql::{Context, InputObject};
use laravel::validation::Validate;

use crate::AppError;
use crate::http::middleware::CanBypass;

#[derive(InputObject, Default, Validate)]
pub struct PaginationInput {
    pub after: Option<String>,
    pub before: Option<String>,

    #[validate(between(1, 100).message("The first must be between 1 and 100"))]
    pub first: Option<i32>,

    #[validate(between(1, 100).message("The last must be between 1 and 100"))]
    pub last: Option<i32>,
}

impl PaginationInput {
    pub async fn validate(&self, ctx: &Context<'_>) -> Result<(), AppError> {
        if ctx.data_unchecked::<CanBypass>().0 {
            return Ok(());
        }

        Validate::validate(self).await.map_err(AppError::from)
    }
}
