#![recursion_limit = "256"]

pub mod actions;
mod app;
pub mod auth;
pub mod config;
mod console;
pub mod enums;
pub mod events;
pub mod features;
pub mod graphql;
pub mod http;
pub mod jobs;
pub mod listeners;
pub mod macros;
pub mod models;
pub mod policies;
pub mod providers;
pub mod routes;
pub mod rules;
pub mod search;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;

pub use app::{configure, create};
use async_graphql::ErrorExtensions;
use laravel::http::{IntoResponse, Response, StatusCode};
use laravel::validation::InvalidInput;

pub type Result<T, E = AppError> = std::result::Result<T, E>;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Unauthenticated")]
    Unauthenticated,
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Validation")]
    Validation(#[from] InvalidInput),
    #[error("Forbidden")]
    Forbidden,
    #[error("Not Found")]
    NotFound,
    #[error("{0}")]
    ForbiddenWithMessage(String),
    #[error("Too Many Requests")]
    RateLimitingExceeded,
    #[error("{0:#}")]
    Database(laravel::Error),
    #[error("{0:#}")]
    Internal(laravel::Error),
    #[error("{}", .0.message)]
    GraphQL(async_graphql::Error),
}

impl From<laravel::Error> for AppError {
    fn from(error: laravel::Error) -> Self {
        if let Some(errors) = error.downcast_ref::<InvalidInput>() {
            return Self::Validation(errors.clone());
        }

        match error.status() {
            StatusCode::UNAUTHORIZED => Self::Unauthenticated,
            StatusCode::FORBIDDEN => Self::ForbiddenWithMessage(error.to_string()),
            StatusCode::NOT_FOUND => Self::NotFound,
            StatusCode::TOO_MANY_REQUESTS => Self::RateLimitingExceeded,
            _ => Self::Database(error),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(error: std::io::Error) -> Self {
        Self::Internal(error.into())
    }
}

impl From<&'static str> for AppError {
    fn from(message: &'static str) -> Self {
        Self::GraphQL(message.into())
    }
}

impl From<async_graphql::Error> for AppError {
    fn from(error: async_graphql::Error) -> Self {
        Self::GraphQL(error)
    }
}

impl From<AppError> for async_graphql::Error {
    fn from(error: AppError) -> Self {
        error.extend()
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::Unauthenticated => (StatusCode::UNAUTHORIZED, "Unauthenticated").into_response(),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized").into_response(),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Forbidden").into_response(),
            AppError::ForbiddenWithMessage(message) => (StatusCode::FORBIDDEN, message).into_response(),
            AppError::NotFound => (StatusCode::NOT_FOUND, "Not Found").into_response(),
            AppError::Validation(_) => (StatusCode::UNPROCESSABLE_ENTITY, "Validation error").into_response(),
            AppError::RateLimitingExceeded => (StatusCode::TOO_MANY_REQUESTS, "Too Many Requests").into_response(),
            AppError::GraphQL(error) => {
                tracing::error!(error = ?error, "graphql error");

                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
            }
            AppError::Database(error) => {
                tracing::error!(error = ?error, "database error");

                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
            }
            AppError::Internal(error) => {
                tracing::error!(
                    error = %format!("{error:#}"),
                    "internal error"
                );

                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
            }
        }
    }
}
