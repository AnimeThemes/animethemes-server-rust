use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::validation::Validate;

use crate::AppError;
use crate::actions::entities::BuilderExt;
use crate::actions::entities::content::submissions::{
    SubmissionReviewInput, accept_change, find_change, save_change, submission,
};
use crate::graphql::types::Sometimes;
use crate::models::auth::User;
use crate::models::content::{Artist, DraftArtist, DraftTheme, SubmissionChange, Theme, ThemeStaff};
use crate::policies::content::themestaff::ThemeStaffPolicy;
use crate::policies::user::submission::SubmissionPolicy;

#[derive(InputObject, Validate)]
#[graphql(name = "SaveThemeStaffInput")]
pub struct SaveThemeStaffInput {
    #[graphql(skip)]
    pub id: Option<u64>,

    pub submission_id: Option<u64>,

    pub change_id: Option<u64>,

    pub review: Option<SubmissionReviewInput>,

    #[validate(exists(Theme::id))]
    pub theme_id: Option<u64>,

    #[validate(exists(DraftTheme::id))]
    pub theme_submission_id: Option<u64>,

    #[validate(exists(Artist::id))]
    pub artist_id: Option<u64>,

    #[validate(exists(DraftArtist::id))]
    pub artist_submission_id: Option<u64>,

    #[validate(min_length(1), max_length(192))]
    pub role: Option<String>,

    #[validate(min_length(1), max_length(192))]
    pub alias: Sometimes<Option<String>>,

    #[validate(min_value(1), max_value(1000))]
    pub relevance: Option<i32>,
}

pub struct SaveThemeStaffAction;

impl SaveThemeStaffAction {
    pub async fn save(id: Option<u64>, mut input: SaveThemeStaffInput, user: &User) -> Result<u64, AppError> {
        input.id = id;

        input.validate().await.map_err(AppError::from)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(id, input, user).await;
        }

        let model = match id {
            Some(id) => Some(ThemeStaff::find_or_fail(id).await?),
            None => None,
        };

        let review = input.review.take();

        let tx = laravel::db::begin().await?;

        let id = Self::save_published(model, input, user).await?.id;

        accept_change::<ThemeStaff>(review, id, user).await?;

        tx.commit().await?;

        Ok(id)
    }

    async fn save_submission(id: Option<u64>, input: SaveThemeStaffInput, user: &User) -> Result<u64, AppError> {
        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let current = match id {
            Some(id) => Some(ThemeStaff::find_or_fail(id).await?),
            None => None,
        };

        let theme_id = input.theme_id.or(current.as_ref().map(|staff| staff.theme_id));

        let existing = find_change::<ThemeStaff>(&submission, input.change_id).await?;

        let edge = save_change::<ThemeStaff>(
            &submission,
            existing,
            id,
            SubmissionChange::create()
                .theme_id(theme_id)
                .theme_submission_id(input.theme_submission_id)
                .artist_id(input.artist_id)
                .artist_submission_id(input.artist_submission_id)
                .role(input.role)
                .relevance(input.relevance.map(i64::from))
                .when_defined(input.alias, |b, v| b.alias(v)),
        )
        .await?;

        tx.commit().await?;

        Ok(edge.id)
    }

    async fn save_published(
        staff: Option<ThemeStaff>,
        input: SaveThemeStaffInput,
        user: &User,
    ) -> Result<ThemeStaff, AppError> {
        match &staff {
            Some(staff) => user.authorize(ThemeStaffPolicy::update, staff).await?,
            None => user.authorize(ThemeStaffPolicy::create, ()).await?,
        }

        let values = ThemeStaff::create()
            .when_some(input.theme_id, |b, v| b.theme_id(v))
            .when_some(input.artist_id, |b, v| b.artist_id(v))
            .when_some(input.role, |b, v| b.role(v))
            .when_some(input.relevance, |b, v| b.relevance(v))
            .when_defined(input.alias, |b, v| b.alias(v));

        let staff = match staff {
            Some(staff) => ThemeStaff::update_or_create(ThemeStaff::id.eq(staff.id), values).await?,
            None => values.await?,
        };

        Ok(staff)
    }

    pub async fn delete(staff: ThemeStaff, _user: &User) -> Result<(), AppError> {
        staff.delete().await?;

        Ok(())
    }
}
