use laravel::auth::Authorizable;
use laravel::feature;

use crate::models::auth::User;
use crate::models::content::{
    SubmissionAnime, SubmissionAnimeComparisonCreate, SubmissionAnimeComparisonType, SubmissionAnimeEdge,
    SubmissionAnimeEdgeCreate,
};
use crate::policies::user::submission::SubmissionAnimePolicy;
use crate::{AppError, features};

pub(crate) async fn authorize_submission(user: &User) -> Result<(), AppError> {
    if user.can(SubmissionAnimePolicy::create_direct_entities, ()).await? {
        return Ok(());
    }

    if !feature::active(features::allow_submissions).await? {
        return Err(AppError::ForbiddenWithMessage(
            "Submissions are currently closed.".into(),
        ));
    }

    user.authorize(SubmissionAnimePolicy::create, ()).await?;

    Ok(())
}

pub(crate) async fn submission(id: Option<u64>, user: &User) -> Result<SubmissionAnime, AppError> {
    let id = id.ok_or_else(|| AppError::ForbiddenWithMessage("submission_id is required".into()))?;

    let submission = SubmissionAnime::query()
        .filter(SubmissionAnime::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    if user.can(SubmissionAnimePolicy::create_direct_entities, ()).await? {
        user.authorize(SubmissionAnimePolicy::update, &submission).await?;
    } else {
        if !feature::active(features::allow_submissions).await? {
            return Err(AppError::ForbiddenWithMessage(
                "Submissions are currently closed.".into(),
            ));
        }

        user.authorize(SubmissionAnimePolicy::append_change, &submission)
            .await?;
    }

    Ok(submission)
}

pub(crate) async fn comparison(
    submission: &SubmissionAnime,
    r#type: SubmissionAnimeComparisonType,
    values: SubmissionAnimeComparisonCreate,
    edge: SubmissionAnimeEdgeCreate,
) -> Result<SubmissionAnimeEdge, AppError> {
    let comparison = values.submission_anime_id(submission.id).r#type(r#type).await?;

    Ok(edge.comparison_id(comparison.id).await?)
}
