use laravel::http::header::USER_AGENT;
use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn require_user_agent(request: Request, next: Next) -> laravel::Result<Response> {
    let user_agent = request.header(USER_AGENT);

    match user_agent {
        Some(_agent) => {
            return Ok(next.run(request).await);
        }
        None => {
            laravel::abort!(403, "Missing User-Agent header");
        }
    }
}
