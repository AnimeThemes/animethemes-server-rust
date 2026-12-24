use async_graphql::{ComplexObject, Context, SimpleObject};

use crate::graphql::loaders::content::global::entry::EntryLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::content::entry::Entry;
use crate::models::user::Rating as RatingModel;
use crate::{AppError, Result};

/// Represents the rating of the authenticated user.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Rating {
    #[graphql(skip)]
    pub entry_id: u64,
    #[graphql(skip)]
    pub user_id: u64,
    /// The score of the rating.
    pub score: f32,
}

#[ComplexObject]
impl Rating {
    async fn entry(&self, ctx: &Context<'_>) -> Result<Entry> {
        let loader = ctx.data_unchecked::<SharedDataLoader<EntryLoader>>();

        Ok(loader.load_one(self.entry_id).await?.ok_or(AppError::NotFound)?.into())
    }
}

impl From<RatingModel> for Rating {
    fn from(model: RatingModel) -> Self {
        Self {
            entry_id: model.entry_id,
            user_id: model.user_id,
            score: model.score,
        }
    }
}
