pub struct DumpGroup {
    pub name: &'static str,
    pub tables: &'static [&'static str],
    pub optional_tables: &'static [&'static str],
}

pub const ADMIN: DumpGroup = DumpGroup {
    name: "admin",
    tables: &["announcements", "dumps", "featured_themes", "features"],
    optional_tables: &["action_events", "activity_log"],
};

pub const AUTH: DumpGroup = DumpGroup {
    name: "auth",
    tables: &["users", "roles", "user_roles", "sanctions", "user_sanctions"],
    optional_tables: &[
        "permissions",
        "role_has_permissions",
        "model_has_permissions",
        "prohibitions",
        "model_prohibitions",
        "sanction_prohibition",
        "external_tokens",
        "personal_access_tokens",
    ],
};

pub const CONTENT: DumpGroup = DumpGroup {
    name: "content",
    tables: &[
        "anime",
        "anime_series",
        "anime_studio",
        "artists",
        "artist_member",
        "audios",
        "entries",
        "entry_video",
        "groups",
        "images",
        "resources",
        "series",
        "songs",
        "song_staff",
        "studios",
        "synonyms",
        "themes",
        "theme_staff",
        "videos",
        "video_scripts",
    ],
    optional_tables: &["imageables", "resourceables", "performances", "song_artist"],
};

pub const DOCUMENT: DumpGroup = DumpGroup {
    name: "document",
    tables: &["pages"],
    optional_tables: &[],
};

pub const LIST: DumpGroup = DumpGroup {
    name: "list",
    tables: &["playlists", "playlist_tracks", "favorites", "ratings", "watch_history"],
    optional_tables: &["external_profiles", "external_entries"],
};

pub const SUBMISSION: DumpGroup = DumpGroup {
    name: "submission",
    tables: &[
        "submissions",
        "submission_changes",
        "draft_anime",
        "draft_artist",
        "draft_entries",
        "draft_groups",
        "draft_images",
        "draft_resources",
        "draft_series",
        "draft_songs",
        "draft_studios",
        "draft_synonyms",
        "draft_themes",
    ],
    optional_tables: &[],
};
