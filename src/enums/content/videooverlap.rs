use async_graphql::Enum;
use laravel::db::{Decode, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum VideoOverlap {
    None = 0,

    Trans = 1,

    Over = 2,
}

impl_enum_project!(VideoOverlap, None, Trans, Over,);

impl Decode for VideoOverlap {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::None),
            1 => Ok(Self::Trans),
            2 => Ok(Self::Over),
            value => Err(laravel::Error::msg(format!("Invalid VideoOverlap: {value}"))),
        }
    }
}

impl TryFrom<i32> for VideoOverlap {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::None),
            1 => Ok(Self::Trans),
            2 => Ok(Self::Over),
            _ => Err(value),
        }
    }
}

impl From<VideoOverlap> for Value<'_> {
    fn from(value: VideoOverlap) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&VideoOverlap> for Value<'_> {
    fn from(value: &VideoOverlap) -> Self {
        (*value).into()
    }
}

impl LocalizedEnum for VideoOverlap {
    fn localize(&self) -> &str {
        match self {
            VideoOverlap::None => "None",
            VideoOverlap::Trans => "Transition",
            VideoOverlap::Over => "Over",
        }
    }
}
