use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum AnimeSeason {
    Winter = 0,
    Spring = 1,
    Summer = 2,
    Fall = 3,
}

impl_enum_project!(AnimeSeason, Winter, Spring, Summer, Fall,);

impl Decode for AnimeSeason {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::Winter),
            1 => Ok(Self::Spring),
            2 => Ok(Self::Summer),
            3 => Ok(Self::Fall),
            value => Err(laravel::Error::msg(format!("Invalid AnimeSeason: {value}"))),
        }
    }
}

impl TryFrom<i32> for AnimeSeason {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Winter),
            1 => Ok(Self::Spring),
            2 => Ok(Self::Summer),
            3 => Ok(Self::Fall),
            _ => Err(value),
        }
    }
}

impl From<AnimeSeason> for Value<'_> {
    fn from(value: AnimeSeason) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&AnimeSeason> for Value<'_> {
    fn from(value: &AnimeSeason) -> Self {
        (*value).into()
    }
}

impl Nullable for AnimeSeason {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}

impl LocalizedEnum for AnimeSeason {
    fn localize(&self) -> &str {
        match self {
            AnimeSeason::Winter => "Winter",
            AnimeSeason::Spring => "Spring",
            AnimeSeason::Summer => "Summer",
            AnimeSeason::Fall => "Fall",
        }
    }
}
