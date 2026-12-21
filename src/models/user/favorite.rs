use laravel::db::Builder;
use laravel::model::{BelongsTo, Column, MorphTo, MorphType, model, morph};
use laravel::time::Timestamp;
use laravel_sortable::Sortable;

use crate::models::auth::User;
use crate::models::content::Entry;

#[morph]
pub enum FavoriteableType {
    Entry(Entry),
}

#[model(table = "favorites", hooks)]
pub struct Favorite {
    #[key]
    pub id: u64,
    pub favoriteable_type: MorphType<FavoriteableType>,
    pub favoriteable_id: u64,
    pub user_id: u64,
    pub position: i64,
    #[default]
    pub created_at: Timestamp,

    #[morph_to]
    pub favoriteable: MorphTo<FavoriteableType>,

    #[belongs_to(foreign_key = "user_id")]
    pub user: BelongsTo<User>,
}

impl Sortable for Favorite {
    fn order_column() -> Column<Self, i64> {
        Self::position
    }

    fn build_sort_query(model: &laravel_sortable::SortSubject<'_, Self>) -> Builder<Self> {
        let user_id = model.get(Self::user_id).copied().unwrap_or_default();
        let favoriteable_type = model.get(Self::favoriteable_type).copied().unwrap();

        Self::query()
            .filter(Self::user_id.eq(user_id))
            .filter(Self::favoriteable_type.eq(favoriteable_type))
    }
}

laravel_sortable::sortable_hooks!(Favorite);
