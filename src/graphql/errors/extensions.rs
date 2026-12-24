use std::collections::BTreeMap;

use async_graphql::{Error, ErrorExtensions};
use convert_case::{Case, Casing};
use laravel::validation::ValidationError;

use crate::AppError;

impl ErrorExtensions for AppError {
    fn extend(&self) -> Error {
        match self {
            AppError::Validation(errors) => {
                let validation: BTreeMap<String, Vec<String>> = errors
                    .errors()
                    .iter()
                    .map(|(field, messages)| (field.to_case(Case::Camel), messages.clone()))
                    .collect();

                let message = format!(
                    "Validation failed for {}",
                    validation.keys().cloned().collect::<Vec<_>>().join(", ")
                );

                Error::new(message).extend_with(|_, extensions| {
                    extensions.set("code", 422);
                    extensions.set("validation", async_graphql::to_value(validation).unwrap());
                })
            }
            AppError::Unauthenticated | AppError::Unauthorized => {
                Error::new(self.to_string()).extend_with(|_, extensions| {
                    extensions.set("code", 401);
                })
            }
            AppError::Forbidden => Error::new(self.to_string()).extend_with(|_, extensions| {
                extensions.set("code", 403);
            }),
            AppError::ForbiddenWithMessage(message) => Error::new(message).extend_with(|_, extensions| {
                extensions.set("code", 403);
            }),
            AppError::NotFound => Error::new(self.to_string()).extend_with(|_, extensions| {
                extensions.set("code", 404);
            }),
            AppError::RateLimitingExceeded => Error::new(self.to_string()).extend_with(|_, extensions| {
                extensions.set("code", 429);
            }),
            AppError::GraphQL(error) => error.clone(),
            AppError::Database(source) => {
                laravel::report(source.clone());

                if laravel::config().app.env.is_local() {
                    Error::new(format!("DEV INTERNAL => {}", source.to_string())).extend_with(|_, extensions| {
                        extensions.set("code", 500);
                    })
                } else {
                    Error::new("Internal Server Error").extend_with(|_, extensions| {
                        extensions.set("code", 500);
                    })
                }
            }
            AppError::Internal(source) => {
                laravel::report(source.clone());

                if laravel::config().app.env.is_local() {
                    Error::new(format!("INTERNAL => {source:#}")).extend_with(|_, extensions| {
                        extensions.set("code", 500);
                    })
                } else {
                    Error::new("Internal Server Error").extend_with(|_, extensions| {
                        extensions.set("code", 500);
                    })
                }
            }
        }
    }
}

impl From<ValidationError> for AppError {
    fn from(err: ValidationError) -> Self {
        match err {
            ValidationError::Invalid(errors) => Self::Validation(errors),
            ValidationError::Failed(error) => Self::from(error),
        }
    }
}
