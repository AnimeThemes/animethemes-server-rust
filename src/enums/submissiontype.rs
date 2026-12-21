use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum SubmissionType {
    Anime = 0,
    Artist = 1,
}

impl_enum_project!(SubmissionType, Anime, Artist,);

impl Decode for SubmissionType {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::Anime),
            1 => Ok(Self::Artist),
            value => Err(laravel::Error::msg(format!("Invalid SubmissionType: {value}"))),
        }
    }
}

impl TryFrom<i32> for SubmissionType {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Anime),
            1 => Ok(Self::Artist),
            _ => Err(value),
        }
    }
}

impl From<SubmissionType> for Value<'_> {
    fn from(value: SubmissionType) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&SubmissionType> for Value<'_> {
    fn from(value: &SubmissionType) -> Self {
        (*value).into()
    }
}

impl LocalizedEnum for SubmissionType {
    fn localize(&self) -> &str {
        match self {
            SubmissionType::Anime => "Anime",
            SubmissionType::Artist => "Artist",
        }
    }
}

impl Nullable for SubmissionType {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}
