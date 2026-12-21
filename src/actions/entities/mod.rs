use async_graphql::MaybeUndefined;
use laravel::validation::Sometimes as LaravelSometimes;

use crate::graphql::types::Sometimes;

pub mod admin;
pub mod content;
pub mod document;
pub mod list;
pub mod user;

pub trait MaybeUndefinedExt<T> {
    fn into_sometimes(self) -> Sometimes<Option<T>>;
}

impl<T> MaybeUndefinedExt<T> for MaybeUndefined<T> {
    fn into_sometimes(self) -> Sometimes<Option<T>> {
        Sometimes(match self {
            Self::Undefined => LaravelSometimes::Missing,
            Self::Null => LaravelSometimes::Present(None),
            Self::Value(value) => LaravelSometimes::Present(Some(value)),
        })
    }
}

pub trait BuilderExt: Sized {
    fn when_some<T>(self, value: Option<T>, callback: impl FnOnce(Self, T) -> Self) -> Self {
        match value {
            Some(value) => callback(self, value),
            None => self,
        }
    }

    fn when_defined<T>(self, value: Sometimes<Option<T>>, callback: impl FnOnce(Self, Option<T>) -> Self) -> Self {
        match value.0 {
            LaravelSometimes::Missing => self,
            LaravelSometimes::Present(value) => callback(self, value),
        }
    }
}

impl<B> BuilderExt for B {}
