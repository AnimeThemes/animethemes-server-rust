use laravel::auth::EmailVerification;
use laravel::config::Section;
use laravel::prelude::*;

use crate::config::client::ClientConfig;
use crate::models::auth::User;

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>, config: Section<ClientConfig>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::to(config.client_profile_url.clone()))
}
