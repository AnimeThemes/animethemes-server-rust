use std::future::Future;

use laravel::auth::Authorizable;
use laravel::model::Relation;
use laravel::{config, feature, storage};

use crate::config::media::MediaConfig;
use crate::models::auth::User;
use crate::models::content::{
    DraftArtist, DraftEntry, DraftImage, DraftResource, DraftSeries, DraftSong, DraftStudio, DraftSynonym, DraftTheme,
    DraftThemeGroup, Submission, SubmissionComparison, SubmissionComparisonCreate, SubmissionComparisonType,
    SubmissionEdge, SubmissionEdgeCreate,
};
use crate::policies::user::submission::SubmissionPolicy;
use crate::{AppError, features};

async fn ensure_open() -> Result<(), AppError> {
    if !feature::active(features::allow_submissions).await? {
        return Err(AppError::ForbiddenWithMessage(
            "Submissions are currently closed.".into(),
        ));
    }

    Ok(())
}

pub(crate) async fn submission(id: Option<u64>, user: &User) -> Result<Submission, AppError> {
    let id = id.ok_or_else(|| AppError::ForbiddenWithMessage("submission_id is required".into()))?;

    let submission = Submission::query()
        .filter(Submission::id.eq(id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    if !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
        ensure_open().await?;
    }

    user.authorize(SubmissionPolicy::edit, &submission).await?;

    Ok(submission)
}

pub(crate) async fn change(
    submission: &Submission,
    comparison_id: Option<u64>,
    r#type: SubmissionComparisonType,
) -> Result<Option<SubmissionEdge>, AppError> {
    let Some(comparison_id) = comparison_id else {
        return Ok(None);
    };

    let comparison = SubmissionComparison::query()
        .filter(SubmissionComparison::id.eq(comparison_id))
        .filter(SubmissionComparison::submission_id.eq(submission.id))
        .filter(SubmissionComparison::r#type.eq(r#type))
        .with(SubmissionComparison::edge)
        .first()
        .await?
        .ok_or(AppError::NotFound)?;

    Ok(Some((*comparison.edge).clone()))
}

pub(crate) async fn comparison(
    submission: &Submission,
    existing: Option<SubmissionEdge>,
    r#type: SubmissionComparisonType,
    values: SubmissionComparisonCreate,
    edge: SubmissionEdgeCreate,
) -> Result<SubmissionEdge, AppError> {
    let edge = match existing {
        Some(existing) => {
            SubmissionEdge::update_or_create(
                SubmissionEdge::id.eq(existing.id),
                edge.comparison_id(existing.comparison_id),
            )
            .await?
        }
        None => {
            let comparison = values.submission_id(submission.id).r#type(r#type).await?;

            edge.comparison_id(comparison.id).await?
        }
    };

    ensure_drafts(submission, &edge).await?;

    Ok(edge)
}

async fn owned<F, Fut>(id: Option<u64>, query: F) -> Result<(), AppError>
where
    F: FnOnce(u64) -> Fut,
    Fut: Future<Output = laravel::Result<bool>>,
{
    match id {
        Some(id) if !query(id).await? => Err(AppError::ForbiddenWithMessage(
            "The change references a draft from another submission.".into(),
        )),
        _ => Ok(()),
    }
}

async fn ensure_drafts(submission: &Submission, edge: &SubmissionEdge) -> Result<(), AppError> {
    let submission_id = submission.id;

    owned(edge.theme_submission_id, |id| {
        DraftTheme::query()
            .filter(DraftTheme::id.eq(id))
            .filter(DraftTheme::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    owned(edge.entry_submission_id, |id| {
        DraftEntry::query()
            .filter(DraftEntry::id.eq(id))
            .filter(DraftEntry::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    owned(edge.resource_submission_id, |id| {
        DraftResource::query()
            .filter(DraftResource::id.eq(id))
            .filter(DraftResource::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    owned(edge.synonym_submission_id, |id| {
        DraftSynonym::query()
            .filter(DraftSynonym::id.eq(id))
            .filter(DraftSynonym::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    owned(edge.image_submission_id, |id| {
        DraftImage::query()
            .filter(DraftImage::id.eq(id))
            .filter(DraftImage::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    owned(edge.song_submission_id, |id| {
        DraftSong::query()
            .filter(DraftSong::id.eq(id))
            .filter(DraftSong::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    owned(edge.group_submission_id, |id| {
        DraftThemeGroup::query()
            .filter(DraftThemeGroup::id.eq(id))
            .filter(DraftThemeGroup::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    for draft in [edge.artist_submission_id, edge.member_submission_id] {
        owned(draft, |id| {
            DraftArtist::query()
                .filter(DraftArtist::id.eq(id))
                .filter(DraftArtist::submission_id.eq(submission_id))
                .exists()
        })
        .await?;
    }

    owned(edge.series_submission_id, |id| {
        DraftSeries::query()
            .filter(DraftSeries::id.eq(id))
            .filter(DraftSeries::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    owned(edge.studio_submission_id, |id| {
        DraftStudio::query()
            .filter(DraftStudio::id.eq(id))
            .filter(DraftStudio::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

    Ok(())
}

pub(crate) fn merge_changed_fields(submission: &Submission, changed: Vec<String>) -> Vec<String> {
    let mut fields = submission
        .changed_fields
        .as_ref()
        .map(|fields| fields.0.clone())
        .unwrap_or_default();

    for field in changed {
        if !fields.contains(&field) {
            fields.push(field);
        }
    }

    fields
}

pub(crate) async fn delete_change(comparison_id: u64, user: &User) -> Result<(), AppError> {
    let tx = laravel::db::begin().await?;

    let comparison = SubmissionComparison::query()
        .filter(SubmissionComparison::id.eq(comparison_id))
        .with(SubmissionComparison::edge)
        .first()
        .await?
        .ok_or(AppError::NotFound)?;

    let submission = submission(Some(comparison.submission_id), user).await?;

    if comparison.image_id.is_some() {
        return Err(AppError::ForbiddenWithMessage(
            "A published image cannot be removed from the submission.".into(),
        ));
    }

    let edge = (*comparison.edge).clone();

    let shared = match comparison.r#type {
        SubmissionComparisonType::Theme => edge
            .theme_submission_id
            .map(|id| SubmissionEdge::theme_submission_id.eq(id)),
        SubmissionComparisonType::Entry => edge
            .entry_submission_id
            .map(|id| SubmissionEdge::entry_submission_id.eq(id)),
        _ => None,
    };

    if let Some(condition) = shared
        && SubmissionEdge::query().filter(condition).count().await? > 1
    {
        return Err(AppError::ForbiddenWithMessage(
            "Remove the changes that depend on this one first.".into(),
        ));
    }

    let image = DraftImage::query()
        .filter(DraftImage::id.is_in(edge.image_submission_id))
        .first()
        .await?;

    comparison.delete().await?;

    DraftTheme::query()
        .filter(DraftTheme::id.is_in(edge.theme_submission_id))
        .filter(!DraftTheme::edges.exists())
        .delete()
        .await?;

    DraftEntry::query()
        .filter(DraftEntry::id.is_in(edge.entry_submission_id))
        .filter(!DraftEntry::edges.exists())
        .delete()
        .await?;

    DraftResource::query()
        .filter(DraftResource::id.is_in(edge.resource_submission_id))
        .filter(!DraftResource::edges.exists())
        .delete()
        .await?;

    DraftSynonym::query()
        .filter(DraftSynonym::id.is_in(edge.synonym_submission_id))
        .filter(!DraftSynonym::edges.exists())
        .delete()
        .await?;

    DraftImage::query()
        .filter(DraftImage::id.is_in(edge.image_submission_id))
        .filter(!DraftImage::edges.exists())
        .delete()
        .await?;

    DraftSong::query()
        .filter(DraftSong::id.is_in(edge.song_submission_id))
        .filter(!DraftSong::edges.exists())
        .delete()
        .await?;

    DraftThemeGroup::query()
        .filter(DraftThemeGroup::id.is_in(edge.group_submission_id))
        .filter(!DraftThemeGroup::edges.exists())
        .delete()
        .await?;

    DraftSeries::query()
        .filter(DraftSeries::id.is_in(edge.series_submission_id))
        .filter(!DraftSeries::edges.exists())
        .delete()
        .await?;

    DraftStudio::query()
        .filter(DraftStudio::id.is_in(edge.studio_submission_id))
        .filter(!DraftStudio::edges.exists())
        .delete()
        .await?;

    DraftArtist::query()
        .filter(
            DraftArtist::id.is_in(
                [edge.artist_submission_id, edge.member_submission_id]
                    .into_iter()
                    .flatten()
                    .filter(|id| Some(*id) != submission.artist_submission_id),
            ),
        )
        .filter(!DraftArtist::artist_edges.exists())
        .filter(!DraftArtist::member_edges.exists())
        .delete()
        .await?;

    tx.commit().await?;

    if let Some(path) = image.and_then(|image| image.path) {
        let disk = config().section::<MediaConfig>().image_submission_disk.clone();

        let _ = storage::disk(&disk)?.delete(&path).await;
    }

    Ok(())
}
