use async_graphql::Enum;
use laravel::db::{Decode, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum PlaylistVisibility {
    Public = 0,
    Private = 1,
    Unlisted = 2,
}

impl_enum_project!(PlaylistVisibility, Public, Private, Unlisted,);

impl Decode for PlaylistVisibility {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::Public),
            1 => Ok(Self::Private),
            2 => Ok(Self::Unlisted),
            value => Err(laravel::Error::msg(format!("Invalid PlaylistVisibility: {value}"))),
        }
    }
}

impl TryFrom<i32> for PlaylistVisibility {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Public),
            1 => Ok(Self::Private),
            2 => Ok(Self::Unlisted),
            _ => Err(value),
        }
    }
}

impl From<PlaylistVisibility> for Value<'_> {
    fn from(value: PlaylistVisibility) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&PlaylistVisibility> for Value<'_> {
    fn from(value: &PlaylistVisibility) -> Self {
        (*value).into()
    }
}

impl LocalizedEnum for PlaylistVisibility {
    fn localize(&self) -> &str {
        match self {
            PlaylistVisibility::Public => "Public",
            PlaylistVisibility::Private => "Private",
            PlaylistVisibility::Unlisted => "Unlisted",
        }
    }
}
