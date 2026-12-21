use laravel::auth::Auth;
use laravel::config::Section;
use laravel::container::Inject;
use laravel::http::middleware::Throttle;
use laravel::http::{Next, Request, Response, middleware};
use spatie_permission::Registrar;
use subtle::ConstantTimeEq;

use crate::config::graphql::GraphqlConfig;
use crate::models::auth::{Role, Roles, User};

#[derive(Debug, Clone, Copy, Default)]
pub struct CanBypass(pub bool);

#[middleware]
pub async fn rate_limit(
    auth: Auth<User>,
    config: Section<GraphqlConfig>,
    registrar: Inject<Registrar<Role>>,
    mut request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let is_internal = match request.header("x-api-token") {
        Some(token) => !config.api_token.is_empty() && bool::from(token.as_bytes().ct_eq(config.api_token.as_bytes())),
        None => false,
    };

    let is_admin = match auth.user().await? {
        Some(user) => registrar.for_model(&user)?.has_role(Roles::Admin).await?,
        None => false,
    };

    let can_bypass = is_internal || is_admin;

    request.extensions_mut().insert(CanBypass(can_bypass));

    if can_bypass {
        return Ok(next.run(request).await);
    }

    Throttle::per_minute(config.rate_limit)
        .bucket("graphql")
        .handle(request, next)
        .await
}
