use async_graphql::{Context, Error, Object, Result, ResultExt};
use loco_rs::app::AppContext;
use sea_orm::{DatabaseConnection, EntityTrait};

use crate::AppError;
use crate::actions::entities::content::synonym::{SaveSynonymAction, SaveSynonymInput};
use crate::entities::content::synonym;
use crate::graphql::types::content::synonym::Synonym;
use crate::middlewares::current_user::CurrentUser;
use crate::policies::content::synonym::SynonymPolicy;
use crate::policies::{Policy, PolicyAction};

#[derive(Default)]
pub struct SynonymMutation;

#[Object]
impl SynonymMutation {
    async fn save_synonym(
        &self,
        ctx: &Context<'_>,
        id: Option<u64>,
        input: SaveSynonymInput,
    ) -> Result<Synonym> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let model = if let Some(id) = id {
            Some(
                synonym::Entity::find_by_id(id)
                    .one(db)
                    .await?
                    .ok_or_else(|| Error::from(AppError::NotFound))?,
            )
        } else {
            None
        };

        if let Some(synonym) = &model {
            SynonymPolicy::check(Some(user), PolicyAction::Update, Some(synonym))
                .authorize()
                .extend()?;
        } else {
            SynonymPolicy::check(Some(user), PolicyAction::Create, None)
                .authorize()
                .extend()?;
        }

        let synonym =
            SaveSynonymAction::save(ctx.data_unchecked::<AppContext>(), model, input, &user)
                .await
                .extend()?;

        Ok(synonym.into())
    }

    async fn delete_synonym(&self, ctx: &Context<'_>, id: u64) -> Result<bool> {
        let user = ctx
            .data::<CurrentUser>()
            .map_err(|_| Error::from(AppError::Unauthenticated))?;

        let db = ctx.data::<DatabaseConnection>()?;

        let synonym = synonym::Entity::find_by_id(id)
            .one(db)
            .await?
            .ok_or_else(|| Error::from(AppError::NotFound))?;

        SynonymPolicy::check(Some(user), PolicyAction::Delete, Some(&synonym))
            .authorize()
            .extend()?;

        SaveSynonymAction::delete(ctx.data_unchecked::<AppContext>(), synonym, &user)
            .await
            .extend()?;

        Ok(true)
    }
}
