use async_graphql::InputObject;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::document::Page;

#[derive(InputObject, Validate)]
#[graphql(name = "SavePageInput")]
pub struct SavePageInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub name: Option<String>,

    #[validate(required_without(id), min_length(1), max_length(255))]
    pub slug: Option<String>,

    #[validate(required_without(id), min_length(1), max_length(65535))]
    pub body: Option<String>,

    pub previous_id: Sometimes<Option<u64>>,

    pub next_id: Sometimes<Option<u64>>,
}

pub struct SavePageAction;

impl SavePageAction {
    pub async fn save(page: Option<Page>, mut input: SavePageInput, _user: &User) -> Result<Page, AppError> {
        input.id = page.as_ref().map(|p| p.id);

        let values = Page::create()
            .when_some(input.name, |b, v| b.name(v))
            .when_some(input.slug, |b, v| b.slug(v))
            .when_some(input.body, |b, v| b.body(v))
            .when_defined(input.previous_id, |b, v| b.previous_id(v))
            .when_defined(input.next_id, |b, v| b.next_id(v));

        let model = match page {
            Some(page) => Page::update_or_create(Page::id.eq(page.id), values).await?,
            None => values.await?,
        };

        Ok(model)
    }

    pub async fn delete(page: Page, _user: &User) -> Result<(), AppError> {
        page.delete().await?;

        Ok(())
    }
}
