use laravel::db::seeder;
use laravel::model::create;

use crate::models::auth::{Role, Roles};

#[seeder(without_events)]
pub async fn roles() -> laravel::Result<()> {
    create_role(Roles::Admin, 250000, Some("#1F8B4C"), false).await?;
    create_role(Roles::ContentModerator, 100000, Some("#2E5A88"), false).await?;
    create_role(Roles::Encoder, 150000, Some("#FFC107"), false).await?;
    create_role(Roles::Developer, 125000, Some("#FF69B4"), false).await?;
    create_role(Roles::Verified, 100000, None, true).await?;
    create_role(Roles::Patron, 75000, Some("#E74C3C"), false).await?;
    create_role(Roles::Contributor, 50000, Some("#052C41"), false).await?;

    Ok(())
}

async fn create_role(role: Roles, priority: i32, color: Option<&str>, default: bool) -> laravel::Result<Role> {
    Role::update_or_create(
        Role::name.eq(role.to_string()),
        create!(Role {
            name: role.to_string(),
            priority,
            color: color.map(|c| c.to_string()),
            guard_name: "web",
            default,
        }),
    )
    .await
}
