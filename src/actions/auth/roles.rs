use spatie_permission::Registrar;

use crate::AppError;
use crate::models::auth::{Role, Roles, User};

pub struct RoleAction;

impl RoleAction {
    pub async fn assign_role(user: &User, role: Roles) -> Result<(), AppError> {
        let registrar = laravel::resolve::<Registrar<Role>>().await?;

        registrar.for_model(user)?.assign_role(role.to_string()).await?;

        Ok(())
    }

    pub async fn remove_role(user: &User, role: Roles) -> Result<(), AppError> {
        let registrar = laravel::resolve::<Registrar<Role>>().await?;

        let permissions = registrar.for_model(user)?;

        if permissions.has_role(role.to_string()).await? {
            permissions.remove_role(role.to_string()).await?;
        }

        Ok(())
    }
}
