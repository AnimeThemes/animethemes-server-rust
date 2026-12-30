use laravel::event::{Event, listener};
use laravel::model::Updated;

use crate::actions::auth::roles::RoleAction;
use crate::models::auth::{Roles, User};

#[listener]
pub async fn sync_verified_role(event: Event<Updated<User>>) -> laravel::Result<()> {
    if event.changes.has(User::email_verified_at) && event.model.email_verified_at.is_some() {
        RoleAction::assign_role(&event.model, Roles::Verified).await?;
    } else if event.changes.has(User::email) {
        RoleAction::remove_role(&event.model, Roles::Verified).await?;
    }

    Ok(())
}
