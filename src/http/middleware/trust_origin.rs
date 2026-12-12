use laravel::config::Section;
use laravel::http::{Next, Request, Response, middleware};

use crate::config::client::ClientConfig;

#[middleware]
pub async fn trusted_origin(config: Section<ClientConfig>, mut request: Request, next: Next) -> Response {
    let trusted = request.header("origin") == Some(&config.client_url);

    if !trusted {
        request.headers_mut().remove("cookie");
    }

    let mut response = next.run(request).await;

    if !trusted {
        response.headers_mut().remove("set-cookie");
    }

    response
}
