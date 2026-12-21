use laravel::auth::Auth;
use laravel::http::header::{CONTENT_LENGTH, CONTENT_TYPE};
use laravel::http::{Next, Request, Response, StatusCode, middleware};

use crate::models::auth::User;

pub const MAX_MULTIPART_BODY_SIZE: u64 = 210 * 1024 * 1024;

fn content_type(request: &Request) -> Option<String> {
    request
        .header(CONTENT_TYPE)
        .and_then(|value| value.split(';').next())
        .map(|value| value.trim().to_ascii_lowercase())
}

#[middleware]
pub async fn require_json_content(request: Request, next: Next) -> laravel::Result<Response> {
    if content_type(&request).as_deref() != Some("application/json") {
        laravel::abort!(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_multipart_upload(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if content_type(&request).as_deref() != Some("multipart/form-data") {
        laravel::abort!(StatusCode::UNSUPPORTED_MEDIA_TYPE);
    }

    if auth.user().await?.is_none() {
        laravel::abort!(StatusCode::UNAUTHORIZED);
    }

    let length = request
        .header(CONTENT_LENGTH)
        .and_then(|value| value.trim().parse::<u64>().ok());

    match length {
        Some(length) if length <= MAX_MULTIPART_BODY_SIZE => {}
        Some(_) => laravel::abort!(StatusCode::PAYLOAD_TOO_LARGE),
        None => laravel::abort!(StatusCode::LENGTH_REQUIRED),
    }

    Ok(next.run(request).await)
}
