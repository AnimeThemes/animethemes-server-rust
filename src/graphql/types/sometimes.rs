use std::borrow::Cow;

use async_graphql::registry::Registry;
use async_graphql::{InputType, InputValueError, InputValueResult, MaybeUndefined, Value};
use laravel::validation::__private::{Decoded, Project, ProjectContext};
use laravel::validation::{InputValue, Sometimes as LaravelSometimes};

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(transparent)]
pub struct Sometimes<T>(pub LaravelSometimes<T>);

impl<T: Project> Project for Sometimes<T> {
    const HAS_TRANSFORM: bool = T::HAS_TRANSFORM;

    fn project<'a>(&'a self, raw: Option<&'a InputValue>, ctx: &ProjectContext) -> Decoded<'a> {
        self.0.project(raw, ctx)
    }

    fn transform(&mut self) {
        self.0.transform();
    }
}

impl<T: InputType> InputType for Sometimes<Option<T>> {
    type RawValueType = T::RawValueType;

    fn type_name() -> Cow<'static, str> {
        MaybeUndefined::<T>::type_name()
    }

    fn qualified_type_name() -> String {
        MaybeUndefined::<T>::qualified_type_name()
    }

    fn create_type_info(registry: &mut Registry) -> String {
        MaybeUndefined::<T>::create_type_info(registry)
    }

    fn parse(value: Option<Value>) -> InputValueResult<Self> {
        let value = value.map(|value| match value {
            Value::String(text) if text.trim().is_empty() => Value::Null,
            value => value,
        });

        let value = MaybeUndefined::<T>::parse(value).map_err(InputValueError::propagate)?;

        Ok(Self(match value {
            MaybeUndefined::Undefined => LaravelSometimes::Missing,
            MaybeUndefined::Null => LaravelSometimes::Present(None),
            MaybeUndefined::Value(value) => LaravelSometimes::Present(Some(value)),
        }))
    }

    fn to_value(&self) -> Value {
        match &self.0 {
            LaravelSometimes::Present(Some(value)) => value.to_value(),
            _ => Value::Null,
        }
    }

    fn as_raw_value(&self) -> Option<&Self::RawValueType> {
        match &self.0 {
            LaravelSometimes::Present(Some(value)) => value.as_raw_value(),
            _ => None,
        }
    }
}

impl<T> Default for Sometimes<T> {
    fn default() -> Self {
        Self(LaravelSometimes::Missing)
    }
}
