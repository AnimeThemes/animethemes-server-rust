use laravel::auth::{Access, policy};

use crate::enums::SubmissionStatus;
use crate::models::auth::{Roles, User};
use crate::models::content::Submission;
use crate::policies::has_any_role;

pub struct SubmissionPolicy;

#[policy]
impl SubmissionPolicy {
    pub fn view_any(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            Access::allow()
        } else {
            Access::deny_with_status(403)
        }
    }

    pub fn view(user: &User, submission: &Submission) -> Access {
        if Some(user.id) == submission.user_id {
            return Access::allow();
        }

        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn create(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Patron]) {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }

    pub fn update(user: &User, submission: &Submission) -> Access {
        if submission.status != SubmissionStatus::Pending {
            return Access::deny_with_status(403);
        }

        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    pub fn append_change(user: &User, submission: &Submission) -> Access {
        if Some(user.id) == submission.user_id {
            if submission.status != SubmissionStatus::Pending {
                return Access::deny_with_status(403);
            }

            return Access::allow();
        }

        Access::deny_as_not_found()
    }

    /// Special permission to bypass submission creation and create direct entities
    pub fn create_direct_entities(user: &User) -> Access {
        if has_any_role(&user.roles, &[Roles::Admin, Roles::Encoder, Roles::ContentModerator]) {
            return Access::allow();
        }

        Access::deny_with_status(403)
    }
}
