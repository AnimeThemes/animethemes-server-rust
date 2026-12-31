use std::sync::Arc;

use async_graphql::extensions::apollo_persisted_queries::{ApolloPersistedQueries, LruCacheStorage};
use async_graphql::http::{GraphiQLSource, MultipartOptions, receive_batch_body};
use async_graphql::{BatchRequest, EmptySubscription, Schema};
use async_graphql_axum::GraphQLResponse;
use async_graphql_axum::rejection::GraphQLRejection;
use futures_util::TryStreamExt;
use laravel::auth::{Auth, EmailVerification, Passwords};
use laravel::axum::Extension;
use laravel::axum::extract::{FromRequest, Request as AxumRequest};
use laravel::axum::response::{Html, IntoResponse as AxumIntoResponse};
use laravel::config::Section;
use laravel::container::{Inject, singleton};
use laravel::context;
use laravel::prelude::*;

use crate::actions::entities::content::video::MAX_VIDEO_SIZE;
use crate::config::graphql::GraphqlConfig;
use crate::graphql::loaders::loaders::RegisterLoaders;
use crate::graphql::mutation::Mutation;
use crate::graphql::query::Query;
use crate::http::middleware::CanBypass;
use crate::models::auth::User;

type AppSchema = Schema<Query, Mutation, EmptySubscription>;

#[derive(Clone)]
pub struct GraphQLSchemas {
    public: AppSchema,
    internal: AppSchema,
}

#[singleton]
pub async fn create_schemas() -> laravel::Result<GraphQLSchemas> {
    let public = Schema::build(Query::default(), Mutation::default(), EmptySubscription)
        .limit_depth(15)
        .limit_complexity(5000)
        .register_loaders(CanBypass(false))
        .extension(ApolloPersistedQueries::new(LruCacheStorage::new(1024)))
        .finish();

    let internal = Schema::build(Query::default(), Mutation::default(), EmptySubscription)
        .register_loaders(CanBypass(true))
        .extension(ApolloPersistedQueries::new(LruCacheStorage::new(256)))
        .finish();

    Ok(GraphQLSchemas { public, internal })
}

pub struct GraphQLRequestBody(BatchRequest);

impl<S: Send + Sync> FromRequest<S> for GraphQLRequestBody {
    type Rejection = GraphQLRejection;

    async fn from_request(request: AxumRequest, _state: &S) -> Result<Self, Self::Rejection> {
        let content_type = request
            .headers()
            .get(laravel::http::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(ToString::to_string);

        let is_multipart = content_type
            .as_deref()
            .is_some_and(|value| value.starts_with("multipart/form-data"));

        let body = request
            .into_body()
            .into_data_stream()
            .map_err(|error| std::io::Error::other(error.to_string()))
            .into_async_read();

        let options = MultipartOptions::default()
            .max_file_size(MAX_VIDEO_SIZE as usize)
            .max_num_files(1);

        let request = receive_batch_body(content_type, body, options)
            .await
            .inspect_err(|error| {
                if is_multipart {
                    tracing::warn!(%error, "Could not read GraphQL upload");
                }
            })?;

        Ok(Self(request))
    }
}

pub async fn graphql_handler(
    schemas: Inject<GraphQLSchemas>,
    auth: Auth<User>,
    passwords: Passwords<User>,
    verification: EmailVerification<User>,
    Extension(can_bypass): Extension<CanBypass>,
    req: GraphQLRequestBody,
) -> laravel::Result<Response> {
    let user = auth.user().await?;

    let schema = if can_bypass.0 {
        &schemas.internal
    } else {
        &schemas.public
    };

    context::add_hidden("actor_id", user.as_ref().map(|user| user.id));

    let request = req
        .0
        .data(auth)
        .data(user)
        .data(can_bypass)
        .data(Arc::new(passwords))
        .data(Arc::new(verification));

    let response = GraphQLResponse::from(schema.execute_batch(request).await);

    Ok(laravel::http::IntoResponse::into_response(
        AxumIntoResponse::into_response(response),
    ))
}

pub async fn graphiql(config: Section<GraphqlConfig>) -> Html<String> {
    Html(GraphiQLSource::build().endpoint(&config.endpoint_path()).finish())
}
