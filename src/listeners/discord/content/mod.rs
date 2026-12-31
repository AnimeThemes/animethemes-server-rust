use laravel::event::{Event, listener};
use laravel::model::{Created, Deleted, Updated};

use crate::events::discord::{DbUpdateNotification, dispatch_discord_notification, has_reported_changes};
use crate::models::Nameable;
use crate::models::content::{
    Anime, AnimeSeries, AnimeStudio, Artist, ArtistMember, Audio, Entry, EntryVideo, Image, Resource, Series, Song,
    SongStaff, Studio, Synonym, Theme, ThemeGroup, ThemeStaff, Video, VideoScript,
};

type Name = (&'static str, String);

#[derive(Clone, Copy)]
enum Action {
    Created,
    Updated,
    Deleted,
}

impl Action {
    fn verb(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Deleted => "deleted",
        }
    }
}

fn record((label, name): Name, action: Action) -> String {
    format!("{label} '**{name}**' has been {}.", action.verb())
}

fn link((foreign_label, foreign): Name, (related_label, related): Name, action: Action) -> String {
    match action {
        Action::Created => {
            format!("{foreign_label} '**{foreign}**' has been attached to {related_label} '**{related}**'.")
        }
        Action::Updated => {
            format!("{foreign_label} '**{foreign}**' for {related_label} '**{related}**' has been updated.")
        }
        Action::Deleted => {
            format!("{foreign_label} '**{foreign}**' has been detached from {related_label} '**{related}**'.")
        }
    }
}

fn owned((label, name): Name, (owner_label, owner): Name, action: Action) -> String {
    format!(
        "{label} '**{name}**' has been {} for {owner_label} '**{owner}**'.",
        action.verb()
    )
}

macro_rules! name {
    ($model:ident, $ty:ty, self) => {
        ($model.label(), $model.get_name().await?)
    };
    ($model:ident, $ty:ty, $field:ident) => {{
        $model.load_missing(<$ty>::$field).await?;

        ($model.$field.label(), $model.$field.get_name().await?)
    }};
}

macro_rules! describe {
    ($model:ident, $ty:ty, $action:expr, record) => {
        record(name!($model, $ty, self), $action)
    };
    ($model:ident, $ty:ty, $action:expr, link($foreign:ident, $related:ident)) => {{
        let foreign = name!($model, $ty, $foreign);
        let related = name!($model, $ty, $related);

        link(foreign, related, $action)
    }};
    ($model:ident, $ty:ty, $action:expr, song_staff) => {{
        let song = name!($model, $ty, song);
        let (label, staff) = name!($model, $ty, self);
        let credit = format!("{staff} ({})", $model.role);

        link(song, (label, credit), $action)
    }};
    ($model:ident, $ty:ty, $action:expr, owned($owner:ident)) => {{
        let subject = name!($model, $ty, self);
        let owner = name!($model, $ty, $owner);

        owned(subject, owner, $action)
    }};
    ($model:ident, $ty:ty, $action:expr, owned_or_record($owner:ident)) => {{
        let subject = name!($model, $ty, self);

        $model.load_missing(<$ty>::$owner).await?;

        match $model.$owner.as_mut() {
            Some(owner) => link(subject, (owner.label(), owner.get_name().await?), $action),
            None => record(subject, $action),
        }
    }};
}

macro_rules! db_update_listeners {
    ($ty:ty, $created:ident, $updated:ident, $deleted:ident, $($kind:tt)+) => {
        #[listener]
        pub async fn $created(event: Event<Created<$ty>>) -> laravel::Result<()> {
            let mut model = event.model.clone();
            let description = describe!(model, $ty, Action::Created, $($kind)+);

            dispatch_discord_notification(&DbUpdateNotification::created(description)).await
        }

        #[listener]
        pub async fn $updated(event: Event<Updated<$ty>>) -> laravel::Result<()> {
            if !has_reported_changes(&event.changes) {
                return Ok(());
            }

            let mut model = event.model.clone();
            let description = describe!(model, $ty, Action::Updated, $($kind)+);

            dispatch_discord_notification(&DbUpdateNotification::updated(description, &event.model, &event.changes))
                .await
        }

        #[listener]
        pub async fn $deleted(event: Event<Deleted<$ty>>) -> laravel::Result<()> {
            let mut model = event.model.clone();
            let description = describe!(model, $ty, Action::Deleted, $($kind)+);

            dispatch_discord_notification(&DbUpdateNotification::deleted(description)).await
        }
    };
}

db_update_listeners!(Anime, anime_created, anime_updated, anime_deleted, record);
db_update_listeners!(Artist, artist_created, artist_updated, artist_deleted, record);
db_update_listeners!(Audio, audio_created, audio_updated, audio_deleted, record);
db_update_listeners!(Entry, entry_created, entry_updated, entry_deleted, record);
db_update_listeners!(Series, series_created, series_updated, series_deleted, record);
db_update_listeners!(Song, song_created, song_updated, song_deleted, record);
db_update_listeners!(Studio, studio_created, studio_updated, studio_deleted, record);
db_update_listeners!(Theme, theme_created, theme_updated, theme_deleted, record);
db_update_listeners!(ThemeGroup, group_created, group_updated, group_deleted, record);
db_update_listeners!(Video, video_created, video_updated, video_deleted, record);
db_update_listeners!(
    VideoScript,
    video_script_created,
    video_script_updated,
    video_script_deleted,
    record
);
db_update_listeners!(
    Image,
    image_created,
    image_updated,
    image_deleted,
    owned_or_record(imageable)
);
db_update_listeners!(
    Resource,
    resource_created,
    resource_updated,
    resource_deleted,
    link(self, resourceable)
);
db_update_listeners!(
    Synonym,
    synonym_created,
    synonym_updated,
    synonym_deleted,
    owned(synonymable)
);
db_update_listeners!(
    SongStaff,
    song_staff_created,
    song_staff_updated,
    song_staff_deleted,
    song_staff
);
db_update_listeners!(
    ThemeStaff,
    theme_staff_created,
    theme_staff_updated,
    theme_staff_deleted,
    link(self, theme)
);
db_update_listeners!(
    AnimeSeries,
    anime_series_created,
    anime_series_updated,
    anime_series_deleted,
    link(anime, series)
);
db_update_listeners!(
    AnimeStudio,
    anime_studio_created,
    anime_studio_updated,
    anime_studio_deleted,
    link(anime, studio)
);
db_update_listeners!(
    ArtistMember,
    artist_member_created,
    artist_member_updated,
    artist_member_deleted,
    link(self, artist)
);
db_update_listeners!(
    EntryVideo,
    entry_video_created,
    entry_video_updated,
    entry_video_deleted,
    link(video, entry)
);
