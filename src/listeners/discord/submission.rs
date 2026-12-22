use laravel::event::{Event, listener};
use laravel::model::{Created, Updated};

use crate::enums::{SubmissionStatus, SubmissionType};
use crate::events::discord::{SubmissionNotification, dispatch_discord_notification};
use crate::models::content::Submission;

#[listener]
pub async fn submission_created(event: Event<Created<Submission>>) -> laravel::Result<()> {
    let mut submission = event.model.clone();

    submission
        .load((
            Submission::anime,
            Submission::anime_submission,
            Submission::artist,
            Submission::artist_submission,
        ))
        .await?;

    let (kind, name) = if submission.r#type == SubmissionType::Artist {
        let draft = submission
            .artist_submission
            .as_ref()
            .and_then(|draft| draft.name.clone());

        (
            "artist",
            draft.or_else(|| submission.artist.as_ref().map(|artist| artist.name.clone())),
        )
    } else {
        let draft = submission
            .anime_submission
            .as_ref()
            .and_then(|draft| draft.title.clone());

        (
            "anime",
            draft.or_else(|| submission.anime.as_ref().map(|anime| anime.title.clone())),
        )
    };

    let description = match name {
        Some(name) => format!("New {kind} submission **#{}** for '**{name}**'.", submission.id),
        None => format!("New {kind} submission **#{}**.", submission.id),
    };

    dispatch_discord_notification(&SubmissionNotification::created(description)).await
}

#[listener]
pub async fn submission_updated(event: Event<Updated<Submission>>) -> laravel::Result<()> {
    let changed = |column: &str| event.changes.iter().any(|change| change.column == column);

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

            dispatch_discord_notification(&SubmissionNotification::reviewed(description)).await?;
        }
    }

    Ok(())
}
