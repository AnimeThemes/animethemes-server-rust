use async_graphql::{InputValueError, InputValueResult, Scalar, ScalarType, Value};
use laravel::time::Timestamp as LaravelTimestamp;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, laravel::Newtype)]
#[serde(transparent)]
pub struct Timestamp(pub LaravelTimestamp);

#[Scalar(name = "DateTime")]
impl ScalarType for Timestamp {
    fn parse(value: Value) -> InputValueResult<Self> {
        match value {
            Value::String(value) => value
                .parse::<LaravelTimestamp>()
                .map(Self)
                .map_err(InputValueError::custom),

            value => Err(InputValueError::expected_type(value)),
        }
    }

    fn to_value(&self) -> Value {
        Value::String(self.0.to_string())
    }
}

impl From<LaravelTimestamp> for Timestamp {
    fn from(value: LaravelTimestamp) -> Self {
        Self(value)
    }
}

impl From<Timestamp> for LaravelTimestamp {
    fn from(value: Timestamp) -> Self {
        value.0
    }
}
