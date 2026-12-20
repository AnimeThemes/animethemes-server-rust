use laravel::auth::Authorizable;
use laravel::feature;

use crate::models::auth::User;
use crate::models::content::{
    Submission, SubmissionComparisonCreate, SubmissionComparisonType, SubmissionEdge, SubmissionEdgeCreate,
};
use crate::policies::user::submission::SubmissionPolicy;
use crate::{AppError, features};

pub(crate) async fn authorize_submission(user: &User) -> Result<(), AppError> {
    if user.can(SubmissionPolicy::create_direct_entities, ()).await? {
        return Ok(());
    }

    if !feature::active(features::allow_submissions).await? {
        return Err(AppError::ForbiddenWithMessage(
            "Submissions are currently closed.".into(),
        ));
    }

    user.authorize(SubmissionPolicy::create, ()).await?;

    Ok(())
}

pub(crate) async fn submission(id: Option<u64>, user: &User) -> Result<Submission, AppError> {
    let id = id.ok_or_else(|| AppError::ForbiddenWithMessage("submission_id is required".into()))?;

    let submission = Submission::query()
        .filter(Submission::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    if user.can(SubmissionPolicy::create_direct_entities, ()).await? {
        user.authorize(SubmissionPolicy::update, &submission).await?;
    } else {
        if !feature::active(features::allow_submissions).await? {
            return Err(AppError::ForbiddenWithMessage(
                "Submissions are currently closed.".into(),
            ));
        }

        user.authorize(SubmissionPolicy::append_change, &submission).await?;
    }

    Ok(submission)
}

pub(crate) async fn comparison(
    submission: &Submission,
    r#type: SubmissionComparisonType,
    values: SubmissionComparisonCreate,
    edge: SubmissionEdgeCreate,
) -> Result<SubmissionEdge, AppError> {
    let comparison = values.submission_id(submission.id).r#type(r#type).await?;

    Ok(edge.comparison_id(comparison.id).await?)
}
