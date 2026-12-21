use laravel::auth::Authenticate;
use laravel::prelude::*;

use crate::http::handlers::verification;
use crate::http::middleware::{self, HandleInertiaRequests};

pub fn routes(route: &mut Router) {
    route
        .middleware(Authenticate)
        .without_middleware::<HandleInertiaRequests>()
        .without_middleware::<middleware::trusted_origin>()
        .group(|route| {
            route.get("/verify-email/{id}/{hash}", verification::verify);
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<HandleInertiaRequests>();
}
