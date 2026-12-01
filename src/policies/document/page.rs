use std::str::FromStr;

use crate::entities::auth::role::{self, Roles};
use crate::entities::document::{page, page_roles};
use crate::enums::document::pageroletype::PageRoleType;
use crate::middlewares::current_user::CurrentUser;
use crate::policies::{Policy, PolicyAction, PolicyResponse, has_any_role};

pub struct PagePolicy;

impl Policy<(&page::Model, &Vec<(page_roles::Model, role::Model)>)> for PagePolicy {
    fn authorize(
        user: Option<&CurrentUser>,
        action: &PolicyAction,
        model: Option<(&page::Model, &Vec<(page_roles::Model, role::Model)>)>,
    ) -> PolicyResponse {
        match action {
            PolicyAction::ViewAny => Self::view_any(),
            PolicyAction::View => Self::view(user, model.expect("Model expected")),
            PolicyAction::Create => Self::create(user.expect("Unauthenticated")),
            PolicyAction::Update => Self::update(
                user.expect("Unauthenticated"),
                model.expect("Model expected"),
            ),
            PolicyAction::Delete => Self::delete(
                user.expect("Unauthenticated"),
                model.expect("Model expected"),
            ),
        }
    }
}

impl PagePolicy {
    fn view_any() -> PolicyResponse {
        PolicyResponse::Allow
    }

    fn view(
        user: Option<&CurrentUser>,
        models: (&page::Model, &Vec<(page_roles::Model, role::Model)>),
    ) -> PolicyResponse {
        let (_, page_roles) = models;

        if !page_roles
            .iter()
            .any(|(pivot, _)| pivot.r#type == PageRoleType::Viewer)
        {
            return PolicyResponse::Allow;
        }

        if let Some(user) = user
            && has_any_role(
                &user.roles,
                page_roles
                    .iter()
                    .filter_map(|(_, role)| Roles::from_str(&role.name).ok())
                    .collect::<Vec<_>>(),
            )
        {
            return PolicyResponse::Allow;
        }

        PolicyResponse::DenyAsNotFound
    }

    fn create(user: &CurrentUser) -> PolicyResponse {
        let has_role = has_any_role(&user.roles, vec![Roles::Admin]);

        if has_role {
            return PolicyResponse::Allow;
        }

        PolicyResponse::Deny
    }

    fn update(
        user: &CurrentUser,
        _models: (&page::Model, &Vec<(page_roles::Model, role::Model)>),
    ) -> PolicyResponse {
        let has_role = has_any_role(&user.roles, vec![Roles::Admin]);

        if has_role {
            return PolicyResponse::Allow;
        }

        PolicyResponse::DenyAsNotFound
    }

    fn delete(
        user: &CurrentUser,
        _models: (&page::Model, &Vec<(page_roles::Model, role::Model)>),
    ) -> PolicyResponse {
        let has_role = has_any_role(&user.roles, vec![Roles::Admin]);

        if has_role {
            return PolicyResponse::Allow;
        }

        PolicyResponse::DenyAsNotFound
    }
}
