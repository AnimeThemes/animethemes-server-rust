use std::sync::Arc;

use laravel::Result;
use laravel::auth::UserProvider;
use laravel::container::Container;
use laravel::hash::PasswordHash;
use laravel::model::{Model, Users};

use crate::models::auth::User;

pub struct UserProviderWithRoles {
    inner: Arc<Users<User>>,
}

impl UserProvider for UserProviderWithRoles {
    type User = User;

    async fn find(&self, id: &<User as Model>::Key) -> Result<Option<User>> {
        let mut user = self.inner.find(id).await?;

        if let Some(user) = user.as_mut() {
            user.load_missing((User::roles, User::sanctions)).await?;
        }

        Ok(user)
    }

    async fn find_for_login(&self, login: &str) -> Result<Option<User>> {
        let mut user = self.inner.find_for_login(login).await?;

        if let Some(user) = user.as_mut() {
            user.load_missing((User::roles, User::sanctions)).await?;
        }

        Ok(user)
    }

    fn __id_column() -> &'static str {
        <Users<User> as UserProvider>::__id_column()
    }

    async fn update_password(&self, user: &User, password: &PasswordHash) -> Result<()> {
        self.inner.update_password(user, password).await
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> Result<()> {
        self.inner.update_remember_token(user, token).await
    }

    async fn mark_email_as_verified(&self, user: &User) -> Result<()> {
        self.inner.mark_email_as_verified(user).await
    }

    async fn __resolve(container: Container) -> Result<Arc<Self>> {
        let inner = <Users<User> as UserProvider>::__resolve(container).await?;

        Ok(Arc::new(Self { inner }))
    }
}
