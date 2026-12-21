use async_graphql::{ComplexObject, Context, Error, Result, SimpleObject, Union};
use laravel::model::MorphType;

use crate::AppError;
use crate::graphql::loaders::content::global::entry::EntryLoader;
use crate::graphql::loaders::content::global::user::UserLoader;
use crate::graphql::loaders::loaders::SharedDataLoader;
use crate::graphql::types::auth::user::User;
use crate::graphql::types::content::entry::Entry;
use crate::models::content::Entry as EntryModel;
use crate::models::user::{Favorite as FavoriteModel, FavoriteableType};

#[derive(Union)]
enum Favoriteable {
    Entry(Entry),
}

/// Represents a favorite of a user.
#[derive(SimpleObject)]
#[graphql(complex)]
pub struct Favorite {
    pub id: u64,
    pub position: i64,
    #[graphql(skip)]
    pub favoriteable_type: MorphType<FavoriteableType>,
    #[graphql(skip)]
    pub favoriteable_id: u64,
    #[graphql(skip)]
    pub user_id: u64,
}

#[ComplexObject]
impl Favorite {
    async fn entry(&self, ctx: &Context<'_>) -> Result<Option<Entry>> {
        if !self.favoriteable_type.is::<EntryModel>() {
            return Ok(None);
        }

        let loader = ctx.data_unchecked::<SharedDataLoader<EntryLoader>>();

        Ok(loader.load_one(self.favoriteable_id).await?.map(Into::into))
    }

    async fn favoriteable(&self, ctx: &Context<'_>) -> Result<Favoriteable> {
        match self.favoriteable_type {
            t if t.is::<EntryModel>() => {
                let loader = ctx.data_unchecked::<SharedDataLoader<EntryLoader>>();

                let entry = loader.load_one(self.favoriteable_id).await?.ok_or(AppError::NotFound)?;

                Ok(Favoriteable::Entry(entry.into()))
            }
            _ => unreachable!(),
        }
    }

    async fn user(&self, ctx: &Context<'_>) -> Result<User> {
        let loader = ctx.data_unchecked::<SharedDataLoader<UserLoader>>();

        Ok(loader
            .load_one(self.user_id)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?
            .into())
    }
}

impl From<FavoriteModel> for Favorite {
    fn from(model: FavoriteModel) -> Self {
        Self {
            id: model.id,
            position: model.position,
            favoriteable_type: model.favoriteable_type,
            favoriteable_id: model.favoriteable_id,
            user_id: model.user_id,
        }
    }
}
