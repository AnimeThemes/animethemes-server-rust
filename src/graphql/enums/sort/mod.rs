use laravel::db::Builder;
use laravel::model::Model;

use crate::graphql::cursor::CursorSort;

pub mod content;
pub mod document;
pub mod list;
pub mod submission;
pub mod user;

pub trait GraphQLSort {
    type Model: Model;

    fn cursor_sort(&self) -> Option<CursorSort>;

    fn apply_sort(&self, query: Builder<Self::Model>) -> Builder<Self::Model>;
}
