use async_graphql::{Context, Object};

use crate::Result;
use crate::graphql::types::admin::currentfeaturedtheme::CurrentFeaturedTheme;
use crate::models::admin::FeaturedTheme;

#[derive(Default)]
pub struct FeaturedThemeQuery;

#[Object]
impl FeaturedThemeQuery {
    async fn current_featured_theme(&self, _ctx: &Context<'_>) -> Result<Option<CurrentFeaturedTheme>> {
        let model = FeaturedTheme::query().filter(FeaturedTheme::current()).first().await?;

        Ok(model.map(Into::into))
    }
}
