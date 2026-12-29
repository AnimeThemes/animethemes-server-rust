use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};
use subtle::ConstantTimeEq;

use crate::config::client::ClientConfig;
use crate::config::graphql::GraphqlConfig;

#[middleware]
pub async fn trusted_origin(
    config: Section<ClientConfig>,
    graphql: Section<GraphqlConfig>,
    mut request: Request,
    next: Next,
) -> Response {
    let safe_method = matches!(request.method().as_str(), "GET" | "HEAD");

    let is_internal = match request.header("x-api-token") {
        Some(token) => {
            !graphql.api_token.is_empty() && bool::from(token.as_bytes().ct_eq(graphql.api_token.as_bytes()))
        }
        None => false,
    };

    let trusted = is_internal
        || match request.header("origin") {
            Some(origin) if origin == &config.client_url => true,
            Some(origin) if request.path() == graphql.endpoint_path() => match graphql.domain.as_deref() {
                Some(domain) => origin.strip_prefix("https://") == Some(domain),
                None => origin == &laravel::config().app.url,
            },
            Some(_) => false,
            None => safe_method && matches!(request.header("sec-fetch-site"), Some("same-origin" | "none")),
        };

    if !trusted {
        request.headers_mut().remove("cookie");
    }

    let mut response = next.run(request).await;

    if !trusted {
        response.headers_mut().remove("set-cookie");
    }

    response
}
