use laravel::db::seeder;
use laravel::model::create;

use crate::models::auth::{Sanction, Sanctions};

#[seeder(without_events)]
pub async fn sanctions() -> laravel::Result<()> {
    create_sanction(Sanctions::PlaylistManagement).await?;
    create_sanction(Sanctions::FavoriteManagement).await?;

    Ok(())
}

async fn create_sanction(sanction: Sanctions) -> laravel::Result<Sanction> {
    Sanction::update_or_create(
        Sanction::name.eq(sanction.to_string()),
        create!(Sanction {
            name: sanction.to_string(),
        }),
    )
    .await
}
