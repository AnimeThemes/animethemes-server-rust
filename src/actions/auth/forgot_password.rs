use laravel::auth::{Passwords, ResetPasswordEmail};
use laravel::http::client::reqwest::Url;
use laravel::mail;

use crate::AppError;
use crate::config::client::ClientConfig;
use crate::models::auth::User;

pub struct ForgotPassword;

impl ForgotPassword {
    pub async fn send_reset_password_email(passwords: &Passwords<User>, email: String) -> Result<(), AppError> {
        let config = laravel::config();
        let config = config.section::<ClientConfig>();

        passwords
            .send_reset_link_with(&email, async |user, token| {
                let mut url = Url::parse(&config.client_reset_password_url)?;

                url.query_pairs_mut().append_pair("token", &token);

                mail::to(&user)
                    .queue(ResetPasswordEmail {
                        url: url.to_string(),
                        token,
                    })
                    .await
            })
            .await?;

        Ok(())
    }
}
