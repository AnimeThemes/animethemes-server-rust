use laravel::console::{Console, command};
use laravel::model::create;

use crate::models::auth::User;

#[command("create:user")]
pub async fn create_user(name: String, email: String, password: String, console: &mut Console) -> laravel::Result<()> {
    let user = create!(User {
        name: name,
        email: email,
        password: password,
        email_verified_at: laravel::now(),
    })
    .await?;

    console.success(format!("User `{}` was created.", user.id));

    Ok(())
}
