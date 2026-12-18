use laravel::db::Condition;
use laravel::feature;

use crate::enums::SubmissionStatus;
use crate::models::auth::{Roles, User};
use crate::models::content::{
    SubmissionAnime, SubmissionAnimeComparison, SubmissionAnimeComparisonCreate, SubmissionAnimeComparisonType,
    SubmissionAnimeEdge, SubmissionAnimeEdgeCreate,
};
use crate::policies::has_any_role;
use crate::{AppError, features};

pub(crate) async fn authorize_submission(user: &User) -> Result<(), AppError> {
    if user.is_moderator() {
        return Ok(());
    }

    if !feature::active(features::allow_submissions).await? {
        return Err(AppError::ForbiddenWithMessage(
            "Submissions are currently closed.".into(),
        ));
    }

    if !has_any_role(&user.roles, &[Roles::Verified]) {
        return Err(AppError::ForbiddenWithMessage(
            "You must be verified to make a submission.".into(),
        ));
    }

    Ok(())
}

pub(crate) async fn submission(id: Option<u64>, user: &User) -> Result<SubmissionAnime, AppError> {
    let id = id.ok_or_else(|| AppError::ForbiddenWithMessage("submission_id is required".into()))?;

    let submission = SubmissionAnime::find_or_fail(id).await?;

    if !user.is_moderator() {
        authorize_submission(user).await?;

        if submission.user_id != Some(user.id) || submission.status != SubmissionStatus::Pending {
            return Err(AppError::Forbidden);
        }
    }

    Ok(submission)
}

pub(crate) fn check_anime(submission: &SubmissionAnime, anime_id: Option<u64>) -> Result<(), AppError> {
    if anime_id.is_some() && anime_id != submission.anime_id {
        return Err(AppError::Forbidden);
    }

    Ok(())
}

pub(crate) async fn check_linked_draft(
    submission: &SubmissionAnime,
    r#type: SubmissionAnimeComparisonType,
    condition: Condition,
) -> Result<(), AppError> {
    if !SubmissionAnimeComparison::query()
        .filter(SubmissionAnimeComparison::submission_anime_id.eq(submission.id))
        .filter(SubmissionAnimeComparison::r#type.eq(r#type))
        .has_where(SubmissionAnimeComparison::edge, condition)
        .exists()
        .await?
    {
        return Err(AppError::NotFound);
    }

    Ok(())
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
