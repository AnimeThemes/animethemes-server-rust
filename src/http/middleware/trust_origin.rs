use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};

use crate::config::client::ClientConfig;

#[middleware]
pub async fn trusted_origin(config: Section<ClientConfig>, mut request: Request, next: Next) -> Response {
    let safe_method = matches!(request.method().as_str(), "GET" | "HEAD");

    let trusted = match request.header("origin") {
        Some(origin) => {
            origin == &config.client_url || (request.path() == "/graphql" && origin == &laravel::config().app.url)
        }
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
