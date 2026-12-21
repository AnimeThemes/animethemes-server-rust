use laravel::auth::EmailVerification;

use crate::AppError;
use crate::models::auth::User;

pub struct VerifyEmail;

impl VerifyEmail {
    pub async fn send_verification_email(verification: &EmailVerification<User>, user: &User) -> Result<(), AppError> {
        verification.send_link(user).await?;

        Ok(())
    }
}
