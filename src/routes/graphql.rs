use laravel::http::middleware::{LimitBody, LimitUploads, PreventRequestForgery, Timeout};
use laravel::prelude::*;

use crate::config::app::AppConfig;
use crate::config::graphql::GraphqlConfig;
use crate::http::handlers::graphql;
use crate::http::middleware;

pub fn routes(route: &mut Router, config: &GraphqlConfig, app_config: &AppConfig) {
    let endpoint = config.endpoint_path();
    let upload = format!("{}/upload", endpoint.trim_end_matches('/'));

    let graphql_routes = |route: &mut Router| {
        route.get("/graphiql", graphql::graphiql);

        route
            .post(&endpoint, graphql::graphql_handler)
            .without_middleware::<PreventRequestForgery>()
            .middleware((middleware::rate_limit, middleware::require_json_content));

        route
            .post(&upload, graphql::graphql_handler)
            .without_middleware::<PreventRequestForgery>()
            .middleware((
                middleware::rate_limit,
                middleware::require_multipart_upload,
                // The GraphQL extractor reads the raw multipart stream.
                LimitBody::bytes(middleware::MAX_MULTIPART_BODY_SIZE as usize),
                LimitUploads::bytes(middleware::MAX_MULTIPART_BODY_SIZE as usize),
                Timeout::after(10.minutes()),
            ));
    };

    match config.domain.as_deref() {
        Some(host) if host != app_config.docker_service => {
            route.domain(host).group(graphql_routes);
            route.domain(&app_config.docker_service).group(graphql_routes);
        }
        Some(host) => route.domain(host).group(graphql_routes),
        None => graphql_routes(route),
    }
}
