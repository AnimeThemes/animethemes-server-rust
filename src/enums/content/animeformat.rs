use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum AnimeFormat {
    TV = 0,
    TVShort = 1,
    OVA = 2,
    Movie = 3,
    Special = 4,
    ONA = 5,
}

impl_enum_project!(AnimeFormat, TV, TVShort, OVA, Movie, Special, ONA,);

impl Decode for AnimeFormat {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::TV),
            1 => Ok(Self::TVShort),
            2 => Ok(Self::OVA),
            3 => Ok(Self::Movie),
            4 => Ok(Self::Special),
            5 => Ok(Self::ONA),
            value => Err(laravel::Error::msg(format!("Invalid AnimeFormat: {value}"))),
        }
    }
}

impl TryFrom<i32> for AnimeFormat {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::TV),
            1 => Ok(Self::TVShort),
            2 => Ok(Self::OVA),
            3 => Ok(Self::Movie),
            4 => Ok(Self::Special),
            5 => Ok(Self::ONA),
            _ => Err(value),
        }
    }
}

impl From<AnimeFormat> for Value<'_> {
    fn from(value: AnimeFormat) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&AnimeFormat> for Value<'_> {
    fn from(value: &AnimeFormat) -> Self {
        (*value).into()
    }
}

impl Nullable for AnimeFormat {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}

impl LocalizedEnum for AnimeFormat {
    fn localize(&self) -> &str {
        match self {
            AnimeFormat::TV => "TV",
            AnimeFormat::TVShort => "TV Short",
            AnimeFormat::OVA => "OVA",
            AnimeFormat::Movie => "Movie",
            AnimeFormat::Special => "Special",
            AnimeFormat::ONA => "ONA",
        }
    }
}
