use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::graphql::types::{Sometimes, Timestamp};
use crate::models::admin::FeaturedTheme;
use crate::models::auth::User;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveFeaturedThemeInput")]
pub struct SaveFeaturedThemeInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id), before(end_at))]
    pub start_at: Option<Timestamp>,

    #[validate(required_without(id), after(start_at))]
    pub end_at: Option<Timestamp>,

    pub entry_id: Sometimes<Option<u64>>,

    pub video_id: Sometimes<Option<u64>>,

    pub user_id: Sometimes<Option<u64>>,
}

pub struct SaveFeaturedThemeAction;

impl SaveFeaturedThemeAction {
    pub async fn save(
        featuredtheme: Option<FeaturedTheme>,
        mut input: SaveFeaturedThemeInput,
        _user: &User,
    ) -> Result<FeaturedTheme, AppError> {
        input.id = featuredtheme.as_ref().map(|a| a.id);

        input.validate().await.map_err(AppError::from)?;

        let values = FeaturedTheme::create()
            .when_some(input.start_at, |b, v| b.start_at(v.0))
            .when_some(input.end_at, |b, v| b.end_at(v.0))
            .when_defined(input.entry_id, |b, v| b.entry_id(v))
            .when_defined(input.video_id, |b, v| b.video_id(v))
            .when_defined(input.user_id, |b, v| b.user_id(v));

        let model = match featuredtheme {
            Some(featuredtheme) => {
                FeaturedTheme::update_or_create(FeaturedTheme::id.eq(featuredtheme.id), values).await?
            }
            None => values.await?,
        };

        Ok(model)
    }

    pub async fn delete(featuredtheme: FeaturedTheme, _user: &User) -> Result<(), AppError> {
        featuredtheme.delete().await?;

        Ok(())
    }
}
