use async_graphql::{InputObject, OneofObject};
use laravel::db;
use laravel::model::MorphType;
use laravel::validation::Validate;

use crate::AppError;
use crate::models::SortableExt;
use crate::models::content::Entry;
use crate::models::user::{Favorite, FavoriteableType as FavoriteableTypeMorph};

#[derive(OneofObject, Copy, Clone)]
pub enum FavoriteableType {
    Entry(u64),
}

impl FavoriteableType {
    pub fn id(&self) -> u64 {
        match self {
            Self::Entry(id) => *id,
        }
    }
}

impl From<FavoriteableType> for MorphType<FavoriteableTypeMorph> {
    fn from(value: FavoriteableType) -> Self {
        match value {
            FavoriteableType::Entry(_) => Self::of::<Entry>(),
        }
    }
}

pub struct ToggleFavoriteActionParameters {
    pub favoriteable: FavoriteableType,
    pub user_id: u64,
}

#[derive(InputObject, Validate)]
#[graphql(name = "UpdateFavoriteInput")]
pub struct UpdateFavoriteActionParameters {
    #[validate(min_value(1))]
    pub position: Option<i64>,
}

pub struct FavoriteAction;

impl FavoriteAction {
    pub async fn toggle(input: ToggleFavoriteActionParameters) -> Result<Option<Favorite>, AppError> {
        let favoriteable_id = input.favoriteable.id();

        let favoriteable: MorphType<FavoriteableTypeMorph> = input.favoriteable.into();

        let favorite = db::transaction(async |_| {
            let query = Favorite::query()
                .filter(Favorite::user_id.eq(input.user_id))
                .filter(Favorite::favoriteable_type.eq(&favoriteable));

            let existing = query
                .clone()
                .filter(Favorite::favoriteable_id.eq(favoriteable_id))
                .first()
                .await?;

            if let Some(model) = existing {
                model.delete().await?;

                return Ok(None);
            }

            let values = Favorite::create().user_id(input.user_id);

            let values = match input.favoriteable {
                FavoriteableType::Entry(id) => {
                    let entry = Entry::find_or_fail(id).await?;

                    values.favoriteable(&entry)
                }
            };

            let model = values.await?;

            Ok(Some(model))
        })
        .await?;

        Ok(favorite)
    }

    pub async fn update_favorite(
        mut favorite: Favorite,
        params: UpdateFavoriteActionParameters,
    ) -> Result<Favorite, AppError> {
        params.validate().await?;

        let transaction = db::begin().await?;

        if let Some(position) = params.position {
            favorite = favorite.move_to(position).await?;
        }

        transaction.commit().await?;

        Ok(favorite)
    }
}
