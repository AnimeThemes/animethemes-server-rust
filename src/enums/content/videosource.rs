use async_graphql::Enum;
use laravel::db::{Decode, Nullable, Row, Value};
use serde::{Deserialize, Serialize};

use crate::enums::LocalizedEnum;
use crate::impl_enum_project;

#[derive(Enum, Debug, Copy, Clone, Eq, PartialEq, Serialize, Deserialize)]
#[repr(i32)]
pub enum VideoSource {
    WEB = 0,

    RAW = 1,

    BD = 2,

    DVD = 3,

    VHS = 4,

    LD = 5,
}

impl_enum_project!(VideoSource, WEB, RAW, BD, DVD, VHS, LD,);

impl Decode for VideoSource {
    fn decode(row: &Row, index: usize) -> laravel::Result<Self> {
        match i32::decode(row, index)? {
            0 => Ok(Self::WEB),
            1 => Ok(Self::RAW),
            2 => Ok(Self::BD),
            3 => Ok(Self::DVD),
            4 => Ok(Self::VHS),
            5 => Ok(Self::LD),
            value => Err(laravel::Error::msg(format!("Invalid VideoSource: {value}"))),
        }
    }
}

impl TryFrom<i32> for VideoSource {
    type Error = i32;

    fn try_from(value: i32) -> std::result::Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::WEB),
            1 => Ok(Self::RAW),
            2 => Ok(Self::BD),
            3 => Ok(Self::DVD),
            4 => Ok(Self::VHS),
            5 => Ok(Self::LD),
            _ => Err(value),
        }
    }
}

impl From<VideoSource> for Value<'_> {
    fn from(value: VideoSource) -> Self {
        Value::Integer(Some(value as i32))
    }
}

impl From<&VideoSource> for Value<'_> {
    fn from(value: &VideoSource) -> Self {
        (*value).into()
    }
}

impl Nullable for VideoSource {
    fn null() -> Value<'static> {
        Value::Integer(None)
    }
}

impl LocalizedEnum for VideoSource {
    fn localize(&self) -> &str {
        match self {
            VideoSource::WEB => "WEB",
            VideoSource::RAW => "RAW",
            VideoSource::BD => "BD",
            VideoSource::DVD => "DVD",
            VideoSource::VHS => "VHS",
            VideoSource::LD => "LD",
        }
    }
}
