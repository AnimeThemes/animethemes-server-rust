use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum ImageFacet {
    SmallCover = 0,
    LargeCover = 1,
    Grill = 2,
    Document = 3,
    Avatar = 4,
    Banner = 5,
}

impl Decode for ImageFacet {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::SmallCover),
            1 => Ok(Self::LargeCover),
            2 => Ok(Self::Grill),
            3 => Ok(Self::Document),
            4 => Ok(Self::Avatar),
            5 => Ok(Self::Banner),
            value => Err(laravel::Error::msg(format!("Invalid ImageFacet: {value}"))),
        }
    }
}

impl TryFrom<i32> for ImageFacet {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::SmallCover),
            1 => Ok(Self::LargeCover),
            2 => Ok(Self::Grill),
            3 => Ok(Self::Document),
            4 => Ok(Self::Avatar),
            5 => Ok(Self::Banner),
            _ => Err(value),
        }
    }
}

impl From<ImageFacet> for Value<'_> {
    fn from(value: ImageFacet) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&ImageFacet> for Value<'_> {
    fn from(value: &ImageFacet) -> Self {
        (*value).into()
    }
}

impl Nullable for ImageFacet {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}

impl LocalizedEnum for ImageFacet {
    fn localize(&self) -> &str {
        match self {
            ImageFacet::SmallCover => "Small Cover",
            ImageFacet::LargeCover => "Large Cover",
            ImageFacet::Grill => "Grill",
            ImageFacet::Document => "Document",
            ImageFacet::Avatar => "Avatar",
            ImageFacet::Banner => "Banner",
        }
    }
}
