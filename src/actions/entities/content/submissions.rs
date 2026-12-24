use std::future::Future;

use async_graphql::InputObject;
use laravel::auth::Authorizable;
use laravel::db::Condition;
use laravel::model::{Model, MorphType, Relation, Variant};
use laravel::validation::Validate;
use laravel::{config, feature, storage};
use serde::Deserialize;

use crate::actions::entities::BuilderExt;
use crate::config::media::MediaConfig;
use crate::enums::SubmissionChangeStatus;
use crate::models::auth::User;
use crate::models::content::{
    Anime, AnimeSeries, AnimeStudio, Artist, ChangeTarget, DraftAnime, DraftArtist, DraftEntry, DraftImage,
    DraftResource, DraftSeries, DraftSong, DraftStudio, DraftSynonym, DraftTheme, DraftThemeGroup, Entry, Image,
    Resource, Series, Song, Studio, Submission, SubmissionChange, SubmissionChangeCreate, Synonym, Theme, ThemeGroup,
    ThemeStaff,
};
use crate::policies::user::submission::SubmissionPolicy;
use crate::{AppError, features};

#[derive(InputObject, Validate, Deserialize, Clone, Copy)]
pub struct SubmissionReviewInput {
    pub id: u64,

    pub edited: bool,
}

impl SubmissionReviewInput {
    fn status(self) -> SubmissionChangeStatus {
        if self.edited {
            SubmissionChangeStatus::PartiallyAccepted
        } else {
            SubmissionChangeStatus::Accepted
        }
    }
}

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

pub(crate) async fn find_change<M: Model>(
    submission: &Submission,
    change_id: Option<u64>,
) -> Result<Option<SubmissionChange>, AppError>
where
    ChangeTarget: Variant<M>,
{
    let Some(change_id) = change_id else {
        return Ok(None);
    };

    let change = SubmissionChange::query()
        .filter(SubmissionChange::id.eq(change_id))
        .filter(SubmissionChange::submission_id.eq(submission.id))
        .filter(SubmissionChange::target_type.eq(MorphType::of::<M>()))
        .first()
        .await?
        .ok_or(AppError::NotFound)?;

    ensure_pending(change.status)?;

    Ok(Some(change))
}

pub(crate) fn ensure_pending(status: SubmissionChangeStatus) -> Result<(), AppError> {
    if status != SubmissionChangeStatus::Pending {
        return Err(AppError::ForbiddenWithMessage(
            "This change has already been reviewed.".into(),
        ));
    }

    Ok(())
}

async fn reviewing(
    submission_id: u64,
    current: SubmissionChangeStatus,
    published: Option<u64>,
    user: &User,
) -> Result<Submission, AppError> {
    let submission = Submission::query()
        .filter(Submission::id.eq(submission_id))
        .lock_for_update()
        .first_or_fail()
        .await?;

    user.authorize(SubmissionPolicy::review, &submission).await?;

    if published.is_none()
        && matches!(
            current,
            SubmissionChangeStatus::Accepted | SubmissionChangeStatus::PartiallyAccepted
        )
    {
        return Err(AppError::ForbiddenWithMessage(
            "This change has already been accepted.".into(),
        ));
    }

    Ok(submission)
}

pub(crate) async fn accept_change<M: Model>(
    review: Option<SubmissionReviewInput>,
    target: u64,
    user: &User,
) -> Result<(), AppError>
where
    ChangeTarget: Variant<M>,
{
    let Some(review) = review else {
        return Ok(());
    };

    let change = SubmissionChange::query()
        .filter(SubmissionChange::id.eq(review.id))
        .filter(SubmissionChange::target_type.eq(MorphType::of::<M>()))
        .first()
        .await?
        .ok_or(AppError::NotFound)?;

    set_change_status(change, review.status(), Some(target), user).await
}

pub(crate) async fn review_change(id: u64, status: SubmissionChangeStatus, user: &User) -> Result<(), AppError> {
    let tx = laravel::db::begin().await?;

    let change = SubmissionChange::query()
        .filter(SubmissionChange::id.eq(id))
        .first()
        .await?
        .ok_or(AppError::NotFound)?;

    match status {
        SubmissionChangeStatus::Pending | SubmissionChangeStatus::Rejected => {
            set_change_status(change, status, None, user).await?;
        }
        SubmissionChangeStatus::Accepted => {
            let target = change
                .target_id
                .ok_or_else(|| AppError::ForbiddenWithMessage("Save the change to accept it.".into()))?;

            set_change_status(change, status, Some(target), user).await?;
        }
        SubmissionChangeStatus::PartiallyAccepted => {
            return Err(AppError::ForbiddenWithMessage("Save the change to accept it.".into()));
        }
    }

    tx.commit().await?;

    Ok(())
}

async fn set_change_status(
    mut change: SubmissionChange,
    status: SubmissionChangeStatus,
    target: Option<u64>,
    user: &User,
) -> Result<(), AppError> {
    let mut submission = reviewing(change.submission_id, change.status, target, user).await?;

    change
        .update()
        .status(status)
        .when_some(target, |b, v| b.target_id(Some(v)))
        .await?;

    if target.is_none() {
        let mut parents = vec![change.id];

        while !parents.is_empty() {
            parents = SubmissionChange::query()
                .filter(SubmissionChange::parent_id.is_in(parents))
                .filter(SubmissionChange::status.ne(SubmissionChangeStatus::Accepted))
                .filter(SubmissionChange::status.ne(SubmissionChangeStatus::PartiallyAccepted))
                .get()
                .await?
                .into_iter()
                .map(|child| child.id)
                .collect::<Vec<_>>();

            SubmissionChange::query()
                .filter(SubmissionChange::id.is_in(parents.clone()))
                .update()
                .status(status)
                .await?;
        }
    }

    if let Some(target) = target
        && is_root(&submission, &change)
    {
        submission
            .update()
            .subject_type(Some(if change.target_type.is::<Anime>() {
                MorphType::of::<Anime>()
            } else {
                MorphType::of::<Artist>()
            }))
            .subject_id(Some(target))
            .await?;
    }

    Ok(())
}

pub(crate) fn is_root(submission: &Submission, change: &SubmissionChange) -> bool {
    match change.anime_submission_id {
        Some(draft) => submission.draft_of::<DraftAnime>() == Some(draft),
        None => {
            change.target_type.is::<Artist>()
                && change.artist_submission_id.is_some()
                && submission.draft_of::<DraftArtist>() == change.artist_submission_id
        }
    }
}

pub(crate) async fn save_change<M: Model>(
    submission: &Submission,
    existing: Option<SubmissionChange>,
    target: Option<u64>,
    values: SubmissionChangeCreate,
) -> Result<SubmissionChange, AppError>
where
    ChangeTarget: Variant<M>,
{
    let values = values.submission_id(submission.id).target_type(MorphType::of::<M>());

    let mut change = match existing {
        Some(existing) => {
            SubmissionChange::update_or_create(
                SubmissionChange::id.eq(existing.id),
                values.target_id(existing.target_id),
            )
            .await?
        }
        None => values.target_id(target).await?,
    };

    ensure_drafts(submission, &change).await?;

    let parent = parent_of(submission, &change).await?;

    if change.parent_id != parent {
        change.update().parent_id(parent).await?;
    }

    Ok(change)
}

async fn parent_of(submission: &Submission, change: &SubmissionChange) -> Result<Option<u64>, AppError> {
    let target = change.target_type;

    if target.is::<Entry>() || target.is::<ThemeStaff>() {
        return owner::<Theme>(
            submission,
            change
                .theme_submission_id
                .map(|id| SubmissionChange::theme_submission_id.eq(id)),
            change.theme_id,
        )
        .await;
    }

    if target.is::<AnimeSeries>() {
        return match change.series_submission_id {
            Some(id) => owner::<Series>(submission, Some(SubmissionChange::series_submission_id.eq(id)), None).await,
            None => Ok(None),
        };
    }

    if target.is::<AnimeStudio>() {
        return match change.studio_submission_id {
            Some(id) => owner::<Studio>(submission, Some(SubmissionChange::studio_submission_id.eq(id)), None).await,
            None => Ok(None),
        };
    }

    if !(target.is::<Resource>() || target.is::<Synonym>() || target.is::<Image>()) {
        return Ok(None);
    }

    if let Some(id) = change.artist_submission_id {
        owner::<Artist>(submission, Some(SubmissionChange::artist_submission_id.eq(id)), None).await
    } else if let Some(id) = change.song_submission_id {
        owner::<Song>(submission, Some(SubmissionChange::song_submission_id.eq(id)), None).await
    } else if let Some(id) = change.studio_submission_id {
        owner::<Studio>(submission, Some(SubmissionChange::studio_submission_id.eq(id)), None).await
    } else if let Some(id) = change.entry_submission_id {
        owner::<Entry>(submission, Some(SubmissionChange::entry_submission_id.eq(id)), None).await
    } else if change.artist_id.is_some() {
        owner::<Artist>(submission, None, change.artist_id).await
    } else if change.song_id.is_some() {
        owner::<Song>(submission, None, change.song_id).await
    } else if let Some(id) = change.studio_id {
        match owner::<Studio>(submission, None, Some(id)).await? {
            Some(parent) => Ok(Some(parent)),
            None => owner::<AnimeStudio>(submission, Some(SubmissionChange::studio_id.eq(id)), None).await,
        }
    } else if change.entry_id.is_some() {
        owner::<Entry>(submission, None, change.entry_id).await
    } else {
        owner::<Anime>(submission, None, None).await
    }
}

async fn owner<M: Model>(
    submission: &Submission,
    draft: Option<Condition>,
    target: Option<u64>,
) -> Result<Option<u64>, AppError>
where
    ChangeTarget: Variant<M>,
{
    let query = SubmissionChange::query()
        .filter(SubmissionChange::submission_id.eq(submission.id))
        .filter(SubmissionChange::target_type.eq(MorphType::of::<M>()));

    let query = match (draft, target) {
        (Some(draft), _) => query.filter(draft),
        (None, Some(target)) => query.filter(SubmissionChange::target_id.eq(target)),
        (None, None) => query,
    };

    Ok(query.first().await?.map(|change| change.id))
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

async fn ensure_drafts(submission: &Submission, edge: &SubmissionChange) -> Result<(), AppError> {
    let submission_id = submission.id;

    owned(edge.anime_submission_id, |id| {
        DraftAnime::query()
            .filter(DraftAnime::id.eq(id))
            .filter(DraftAnime::submission_id.eq(submission_id))
            .exists()
    })
    .await?;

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

pub(crate) async fn delete_change(change_id: u64, user: &User) -> Result<(), AppError> {
    let tx = laravel::db::begin().await?;

    let change = SubmissionChange::query()
        .filter(SubmissionChange::id.eq(change_id))
        .first()
        .await?
        .ok_or(AppError::NotFound)?;

    let submission = submission(Some(change.submission_id), user).await?;

    ensure_pending(change.status)?;

    if is_root(&submission, &change) {
        return Err(AppError::ForbiddenWithMessage(
            "The main change cannot be removed from the submission.".into(),
        ));
    }

    if SubmissionChange::query()
        .filter(SubmissionChange::parent_id.eq(change.id))
        .exists()
        .await?
    {
        return Err(AppError::ForbiddenWithMessage(
            "Remove the changes that depend on this one first.".into(),
        ));
    }

    let edge = change.clone();

    let shared = if change.target_type.is::<Theme>() {
        edge.theme_submission_id
            .map(|id| SubmissionChange::theme_submission_id.eq(id))
    } else if change.target_type.is::<Entry>() {
        edge.entry_submission_id
            .map(|id| SubmissionChange::entry_submission_id.eq(id))
    } else if change.target_type.is::<Song>() {
        edge.song_submission_id
            .map(|id| SubmissionChange::song_submission_id.eq(id))
    } else if change.target_type.is::<ThemeGroup>() {
        edge.group_submission_id
            .map(|id| SubmissionChange::group_submission_id.eq(id))
    } else if change.target_type.is::<Series>() {
        edge.series_submission_id
            .map(|id| SubmissionChange::series_submission_id.eq(id))
    } else if change.target_type.is::<Studio>() {
        edge.studio_submission_id
            .map(|id| SubmissionChange::studio_submission_id.eq(id))
    } else if change.target_type.is::<Artist>() {
        edge.artist_submission_id
            .map(|id| SubmissionChange::artist_submission_id.eq(id) | SubmissionChange::member_submission_id.eq(id))
    } else {
        None
    };

    if let Some(condition) = shared
        && SubmissionChange::query().filter(condition).count().await? > 1
    {
        return Err(AppError::ForbiddenWithMessage(
            "Remove the changes that depend on this one first.".into(),
        ));
    }

    let image = DraftImage::query()
        .filter(DraftImage::id.is_in(edge.image_submission_id))
        .first()
        .await?;

    change.delete().await?;

    DraftTheme::query()
        .filter(DraftTheme::id.is_in(edge.theme_submission_id))
        .filter(!DraftTheme::changes.exists())
        .delete()
        .await?;

    DraftEntry::query()
        .filter(DraftEntry::id.is_in(edge.entry_submission_id))
        .filter(!DraftEntry::changes.exists())
        .delete()
        .await?;

    DraftResource::query()
        .filter(DraftResource::id.is_in(edge.resource_submission_id))
        .filter(!DraftResource::changes.exists())
        .delete()
        .await?;

    DraftSynonym::query()
        .filter(DraftSynonym::id.is_in(edge.synonym_submission_id))
        .filter(!DraftSynonym::changes.exists())
        .delete()
        .await?;

    DraftImage::query()
        .filter(DraftImage::id.is_in(edge.image_submission_id))
        .filter(!DraftImage::changes.exists())
        .delete()
        .await?;

    DraftSong::query()
        .filter(DraftSong::id.is_in(edge.song_submission_id))
        .filter(!DraftSong::changes.exists())
        .delete()
        .await?;

    DraftThemeGroup::query()
        .filter(DraftThemeGroup::id.is_in(edge.group_submission_id))
        .filter(!DraftThemeGroup::changes.exists())
        .delete()
        .await?;

    DraftSeries::query()
        .filter(DraftSeries::id.is_in(edge.series_submission_id))
        .filter(!DraftSeries::changes.exists())
        .delete()
        .await?;

    DraftStudio::query()
        .filter(DraftStudio::id.is_in(edge.studio_submission_id))
        .filter(!DraftStudio::changes.exists())
        .delete()
        .await?;

    DraftArtist::query()
        .filter(
            DraftArtist::id.is_in(
                [edge.artist_submission_id, edge.member_submission_id]
                    .into_iter()
                    .flatten()
                    .filter(|id| Some(*id) != submission.draft_of::<DraftArtist>()),
            ),
        )
        .filter(!DraftArtist::artist_changes.exists())
        .filter(!DraftArtist::member_changes.exists())
        .delete()
        .await?;

    tx.commit().await?;

    if let Some(path) = image.and_then(|image| image.path) {
        let disk = config().section::<MediaConfig>().image_submission_disk.clone();

        if let Err(error) = storage::disk(&disk)?.delete(&path).await {
            laravel::report(error);
        }
    }

    Ok(())
}
