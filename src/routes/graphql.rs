use laravel::http::middleware::{LimitUploads, PreventRequestForgery, Timeout};
use laravel::prelude::*;

use crate::http::handlers::graphql;
use crate::http::middleware;

pub fn routes(route: &mut Router) {
    route.get("/", graphql::graphiql);

    route
        .post("/graphql", graphql::graphql_handler)
        .without_middleware::<PreventRequestForgery>()
        .middleware((middleware::rate_limit, middleware::require_json_content));

    route
        .post("/graphql/upload", graphql::graphql_handler)
        .without_middleware::<PreventRequestForgery>()
        .middleware((
            middleware::rate_limit,
            middleware::require_multipart_upload,
            LimitUploads::bytes(middleware::MAX_MULTIPART_BODY_SIZE as usize),
            Timeout::after(10.minutes()),
        ));
}
