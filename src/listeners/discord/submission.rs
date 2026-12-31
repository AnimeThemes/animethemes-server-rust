use laravel::event::{Event, listener};
use laravel::model::{Created, Updated};

use crate::enums::{SubmissionStatus, SubmissionType};
use crate::events::discord::{SubmissionNotification, dispatch_discord_notification};
use crate::models::content::{Submission, SubmissionDraft, SubmissionSubject};

#[listener]
pub async fn submission_created(event: Event<Created<Submission>>) -> laravel::Result<()> {
    if event.model.subject_id.is_some() {
        notify_created(event.model.clone()).await?;
    }

    Ok(())
}

#[listener]
pub async fn submission_updated(event: Event<Updated<Submission>>) -> laravel::Result<()> {
    let changed = |column: &str| event.changes.iter().any(|change| change.column == column);

    if changed(Submission::draft_id.name()) && event.model.draft_id.is_some() && event.model.subject_id.is_none() {
        notify_created(event.model.clone()).await?;
    }

    if changed(Submission::moderator_id.name()) && event.model.moderator_id.is_some() {
        let mut submission = event.model.clone();

        submission.load(Submission::moderator).await?;

        if let Some(moderator) = submission.moderator.as_ref() {
            let description = format!(
                "Submission **#{}** has been assigned to **{}**.",
                submission.id, moderator.name
            );

            dispatch_discord_notification(&SubmissionNotification::assigned(description)).await?;
        }
    }

    if changed(Submission::status.name()) {
        let action = match event.model.status {
            SubmissionStatus::Pending => None,
            SubmissionStatus::Rejected => Some("rejected"),
            SubmissionStatus::PartiallyAccepted => Some("partially accepted"),
            SubmissionStatus::Accepted => Some("accepted"),
            SubmissionStatus::Locked => Some("locked"),
        };

        if let Some(action) = action {
            let description = format!("Submission **#{}** has been {action}.", event.model.id);

            dispatch_discord_notification(&SubmissionNotification::reviewed(description, event.model.status)).await?;
        }
    }

    Ok(())
}

async fn notify_created(mut submission: Submission) -> laravel::Result<()> {
    submission.load((Submission::subject, Submission::draft)).await?;

    let draft = match submission.draft.as_ref() {
        Some(SubmissionDraft::Anime(draft)) => draft.title.clone(),
        Some(SubmissionDraft::Artist(draft)) => draft.name.clone(),
        None => None,
    };

    let subject = match submission.subject.as_ref() {
        Some(SubmissionSubject::Anime(anime)) => Some(anime.title.clone()),
        Some(SubmissionSubject::Artist(artist)) => Some(artist.name.clone()),
        None => None,
    };

    let kind = match submission.kind() {
        Some(SubmissionType::Anime) => "anime ",
        Some(SubmissionType::Artist) => "artist ",
        None => "",
    };

    let description = match draft.or(subject) {
        Some(name) => format!("New {kind}submission **#{}** for '**{name}**'.", submission.id),
        None => format!("New {kind}submission **#{}**.", submission.id),
    };

    dispatch_discord_notification(&SubmissionNotification::created(description, submission.id)).await
}
