use std::sync::Arc;

use async_graphql::{Context, InputObject, Object, Result, ResultExt};
use laravel::auth::{Auth, EmailVerification, Passwords};
use laravel::feature;
use laravel::hash::Password;

use crate::actions::auth::forgot_password::ForgotPassword;
use crate::actions::auth::register::{Register, RegisterParameters};
use crate::actions::auth::reset_password::{ResetPassword, ResetPasswordParams};
use crate::actions::auth::update_user_information::{UpdateUserInformation, UpdateUserInformationInput};
use crate::actions::auth::update_user_password::{UpdateUserPassword, UpdateUserPasswordParameters};
use crate::actions::auth::verify_email::VerifyEmail;
use crate::graphql::is_development;
use crate::graphql::types::auth::me::Me;
use crate::models::auth::User;
use crate::{AppError, features};

#[derive(InputObject, Clone)]
#[graphql(name = "LoginInput")]
pub struct LoginInput {
    pub email: String,

    #[graphql(secret)]
    pub password: String,

    #[graphql(default = false)]
    pub remember: bool,
}

#[derive(Default)]
pub struct AuthMutation;

#[Object]
impl AuthMutation {
    #[graphql(visible = "is_development")]
    pub async fn register(&self, ctx: &Context<'_>, input: RegisterParameters) -> Result<Me> {
        if !feature::active(features::allow_registration).await? {
            return Err(AppError::ForbiddenWithMessage("Feature disabled".to_string())).extend()?;
        }

        let user = Register::register(input).await.extend()?;

        let auth = ctx.data::<Auth<User>>()?;

        auth.login(&user).await?;

        Ok(Me::from(user))
    }

    #[graphql(visible = "is_development")]
    pub async fn login(&self, ctx: &Context<'_>, input: LoginInput) -> Result<Me> {
        let auth = ctx.data::<Auth<User>>()?;

        let user = auth
            .attempt(input.email.as_str(), &Password::from(input.password))
            .remember(input.remember)
            .await
            .map_err(|e| AppError::from(e))
            .extend()?;

        Ok(user.into())
    }

    #[graphql(visible = "is_development")]
    pub async fn update_user_information(&self, ctx: &Context<'_>, input: UpdateUserInformationInput) -> Result<bool> {
        let auth = ctx.data::<Auth<User>>()?;

        let user = auth.user().await?.ok_or_else(|| AppError::Unauthenticated).extend()?;

        let result = UpdateUserInformation::update(user.clone(), user, input)
            .await
            .extend()?;

        Ok(result)
    }

    #[graphql(visible = "is_development")]
    pub async fn update_password(&self, ctx: &Context<'_>, input: UpdateUserPasswordParameters) -> Result<bool> {
        let auth = ctx.data::<Auth<User>>()?;

        let user = auth.user().await?.ok_or(AppError::Unauthenticated).extend()?;

        UpdateUserPassword::update(user, input).await.extend()?;

        Ok(true)
    }

    #[graphql(visible = "is_development")]
    pub async fn forgot_password(&self, ctx: &Context<'_>, email: String) -> Result<bool> {
        let passwords = ctx.data::<Arc<Passwords<User>>>()?;

        ForgotPassword::send_reset_password_email(passwords, email)
            .await
            .extend()?;

        Ok(true)
    }

    #[graphql(visible = "is_development")]
    pub async fn reset_password(&self, ctx: &Context<'_>, input: ResetPasswordParams) -> Result<bool> {
        let passwords = ctx.data::<Arc<Passwords<User>>>()?;

        ResetPassword::reset_password(passwords, input).await.extend()?;

        Ok(true)
    }

    #[graphql(visible = "is_development")]
    pub async fn resend_email_verification(&self, ctx: &Context<'_>) -> Result<bool> {
        let user = ctx
            .data::<Auth<User>>()?
            .user()
            .await?
            .ok_or(AppError::Unauthenticated)
            .extend()?;

        let verification = ctx.data::<Arc<EmailVerification<User>>>()?;

        VerifyEmail::send_verification_email(verification, &user)
            .await
            .extend()?;

        Ok(true)
    }

    #[graphql(visible = "is_development")]
    pub async fn logout(&self, ctx: &Context<'_>) -> Result<bool> {
        let auth = ctx.data::<Auth<User>>()?;

        auth.logout().await?;

        Ok(true)
    }
}
