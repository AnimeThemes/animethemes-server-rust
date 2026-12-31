use laravel::context;
use laravel::db::Value;
use laravel::model::{Changes, Model};
use serde::Serialize;
use serenity::all::{CreateActionRow, CreateButton, CreateEmbed, CreateEmbedFooter, CreateMessage};

use crate::config::services::Services;
use crate::enums::SubmissionStatus;
use crate::jobs::SendDiscordNotificationJob;
use crate::models::auth::User;

const IGNORED_COLUMNS: &[&str] = &["created_at", "updated_at", "deleted_at"];

const CREATED_COLOR: u32 = 3066993;
const UPDATED_COLOR: u32 = 16776960;
const DELETED_COLOR: u32 = 15158332;

pub fn created_embed(user: Option<&User>) -> CreateEmbed {
    with_auth_footer(CreateEmbed::new().color(CREATED_COLOR), user)
}

pub fn updated_embed<M: Model + Serialize>(user: Option<&User>, model: &M, changes: &Changes<M>) -> CreateEmbed {
    with_auth_footer(
        change_fields(CreateEmbed::new().color(UPDATED_COLOR), model, changes),
        user,
    )
}

pub fn deleted_embed(user: Option<&User>) -> CreateEmbed {
    with_auth_footer(CreateEmbed::new().color(DELETED_COLOR), user)
}

pub fn has_reported_changes<M>(changes: &Changes<M>) -> bool {
    changes.iter().any(|change| !IGNORED_COLUMNS.contains(&change.column))
}

fn change_fields<M: Model + Serialize>(mut embed: CreateEmbed, model: &M, changes: &Changes<M>) -> CreateEmbed {
    let serialized = serde_json::to_value(model).ok();

    for change in changes.iter() {
        if IGNORED_COLUMNS.contains(&change.column) {
            continue;
        }

        let visible = serialized.as_ref().and_then(|json| json.get(change.column)).is_some();

        let (old, new) = if visible {
            (attribute_value(&change.old), attribute_value(&change.new))
        } else {
            ("-".to_string(), "-".to_string())
        };

        embed = embed
            .field("Attribute", change.column, true)
            .field("Old", old, true)
            .field("New", new, true);
    }

    embed
}

fn with_auth_footer(embed: CreateEmbed, user: Option<&User>) -> CreateEmbed {
    match user {
        Some(user) => embed.footer(auth_footer(user)),
        None => embed,
    }
}

fn auth_footer(user: &User) -> CreateEmbedFooter {
    CreateEmbedFooter::new(user.name.clone()).icon_url(user.avatar_url().to_string())
}

fn attribute_value(value: &Value<'_>) -> String {
    fn display<T: std::fmt::Display>(value: &Option<T>) -> String {
        match value {
            Some(value) => value.to_string(),
            None => "*(null)*".to_string(),
        }
    }

    match value {
        Value::Text(v) => display(v),
        Value::Boolean(v) => display(v),
        Value::SmallInteger(v) => display(v),
        Value::Integer(v) => display(v),
        Value::BigInteger(v) => display(v),
        Value::UnsignedInteger(v) => display(v),
        Value::Real(v) => display(v),
        Value::Double(v) => display(v),
        Value::Decimal(v) => display(v),
        Value::Date(v) => display(v),
        Value::Time(v) => display(v),
        Value::DateTime(v) => display(v),
        Value::Timestamp(v) => display(v),
        Value::Uuid(v) => display(v),
        Value::Ulid(v) => display(v),
        _ => "(unsupported value)".to_string(),
    }
}

pub trait DiscordNotifiableEvent {
    fn should_send_discord_message(&self) -> bool {
        true
    }

    fn get_discord_channel(&self) -> u64;

    fn get_message(&self, user: Option<&User>) -> CreateMessage;
}

pub async fn dispatch_discord_notification<E: DiscordNotifiableEvent>(event: &E) -> laravel::Result<()> {
    if !event.should_send_discord_message() {
        return Ok(());
    }

    let user = match context::get_hidden::<u64>("actor_id") {
        Some(id) => User::find(id).await?,
        None => None,
    };

    SendDiscordNotificationJob {
        channel_id: event.get_discord_channel(),
        message: serde_json::to_value(event.get_message(user.as_ref()))?,
    }
    .dispatch()
    .await?;

    Ok(())
}

pub struct DbUpdateNotification {
    embed: CreateEmbed,
}

impl DbUpdateNotification {
    pub fn created(description: String) -> Self {
        Self {
            embed: CreateEmbed::new().color(CREATED_COLOR).description(description),
        }
    }

    pub fn updated<M: Model + Serialize>(description: String, model: &M, changes: &Changes<M>) -> Self {
        Self {
            embed: change_fields(CreateEmbed::new().color(UPDATED_COLOR), model, changes).description(description),
        }
    }

    pub fn deleted(description: String) -> Self {
        Self {
            embed: CreateEmbed::new().color(DELETED_COLOR).description(description),
        }
    }

    fn channel() -> Option<u64> {
        laravel::config().section::<Services>().discord_db_updates_channel_id
    }
}

impl DiscordNotifiableEvent for DbUpdateNotification {
    fn should_send_discord_message(&self) -> bool {
        Self::channel().is_some()
    }

    fn get_discord_channel(&self) -> u64 {
        Self::channel().unwrap_or_default()
    }

    fn get_message(&self, user: Option<&User>) -> CreateMessage {
        CreateMessage::new().embed(with_auth_footer(self.embed.clone(), user))
    }
}

pub struct SubmissionNotification {
    embed: CreateEmbed,
    link: Option<CreateButton>,
}

impl SubmissionNotification {
    pub fn created(description: String, id: u64) -> Self {
        Self {
            embed: CreateEmbed::new().color(CREATED_COLOR).description(description),
            link: Some(CreateButton::new_link(format!("https://animethemes.moe/submissions/{id}")).label("View")),
        }
    }

    pub fn assigned(description: String) -> Self {
        Self {
            embed: CreateEmbed::new().color(CREATED_COLOR).description(description),
            link: None,
        }
    }

    pub fn reviewed(description: String, status: SubmissionStatus) -> Self {
        let color = match status {
            SubmissionStatus::Accepted | SubmissionStatus::PartiallyAccepted => CREATED_COLOR,
            SubmissionStatus::Rejected => DELETED_COLOR,
            SubmissionStatus::Pending | SubmissionStatus::Locked => UPDATED_COLOR,
        };

        Self {
            embed: CreateEmbed::new().color(color).description(description),
            link: None,
        }
    }

    fn channel() -> Option<u64> {
        laravel::config().section::<Services>().discord_submissions_channel_id
    }
}

impl DiscordNotifiableEvent for SubmissionNotification {
    fn should_send_discord_message(&self) -> bool {
        Self::channel().is_some()
    }

    fn get_discord_channel(&self) -> u64 {
        Self::channel().unwrap_or_default()
    }

    fn get_message(&self, user: Option<&User>) -> CreateMessage {
        let message = CreateMessage::new().embed(with_auth_footer(self.embed.clone(), user));

        match &self.link {
            Some(button) => message.components(vec![CreateActionRow::Buttons(vec![button.clone()])]),
            None => message,
        }
    }
}
