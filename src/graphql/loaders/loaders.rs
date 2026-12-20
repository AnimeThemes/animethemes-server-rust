use std::sync::Arc;
use std::time::Duration;

use async_graphql::dataloader::{DataLoader, NoCache};
use async_graphql::{EmptySubscription, SchemaBuilder};
use laravel::config;

use crate::config::graphql::GraphqlConfig;
use crate::graphql::loaders::auth::user::user_anime_submissions::UserAnimeSubmissionsLoader;
use crate::graphql::loaders::auth::user::user_favorites::UserFavoritesLoader;
use crate::graphql::loaders::auth::user::user_playlists::UserPlaylistsLoader;
use crate::graphql::loaders::auth::user::user_ratings::UserRatingsLoader;
use crate::graphql::loaders::auth::user::user_roles::UserRolesLoader;
use crate::graphql::loaders::auth::user::user_watchhistory::UserWatchHistoryLoader;
use crate::graphql::loaders::content::anime::anime_images::AnimeImagesLoader;
use crate::graphql::loaders::content::anime::anime_resources::AnimeResourcesLoader;
use crate::graphql::loaders::content::anime::anime_series::AnimeSeriesLoader;
use crate::graphql::loaders::content::anime::anime_studios::AnimeStudiosLoader;
use crate::graphql::loaders::content::anime::anime_synonyms::AnimeSynonymsLoader;
use crate::graphql::loaders::content::anime::anime_themes::ThemesLoader;
use crate::graphql::loaders::content::artist::artist_groups::ArtistGroupsLoader;
use crate::graphql::loaders::content::artist::artist_images::ArtistImagesLoader;
use crate::graphql::loaders::content::artist::artist_members::ArtistMembersLoader;
use crate::graphql::loaders::content::artist::artist_membersongstaffs::ArtistMemberSongStaffsLoader;
use crate::graphql::loaders::content::artist::artist_resources::ArtistResourcesLoader;
use crate::graphql::loaders::content::artist::artist_songstaffs::ArtistSongStaffsLoader;
use crate::graphql::loaders::content::artist::artist_synonyms::ArtistSynonymsLoader;
use crate::graphql::loaders::content::artist::artist_themestaffs::ArtistThemeStaffsLoader;
use crate::graphql::loaders::content::entry::entry_videos::EntryVideosLoader;
use crate::graphql::loaders::content::global::anime::{AnimeLoader, DraftAnimeLoader};
use crate::graphql::loaders::content::global::animeseries::AnimeSeriesModelLoader;
use crate::graphql::loaders::content::global::animestudio::AnimeStudioModelLoader;
use crate::graphql::loaders::content::global::artist::{ArtistLoader, ArtistMemberModelLoader, DraftArtistLoader};
use crate::graphql::loaders::content::global::audio::AudioLoader;
use crate::graphql::loaders::content::global::entry::{DraftEntryLoader, EntryLoader};
use crate::graphql::loaders::content::global::image::{DraftImageLoader, ImageLoader};
use crate::graphql::loaders::content::global::page::PageLoader;
use crate::graphql::loaders::content::global::playlist::PlaylistLoader;
use crate::graphql::loaders::content::global::resource::{DraftResourceLoader, ResourceLoader};
use crate::graphql::loaders::content::global::series::{DraftSeriesLoader, SeriesLoader};
use crate::graphql::loaders::content::global::song::{DraftSongLoader, SongLoader};
use crate::graphql::loaders::content::global::songstaff::SongStaffLoader;
use crate::graphql::loaders::content::global::studio::{DraftStudioLoader, StudioLoader};
use crate::graphql::loaders::content::global::synonym::{DraftSynonymLoader, SynonymLoader};
use crate::graphql::loaders::content::global::theme::{DraftThemeLoader, ThemeLoader, ThemeStaffModelLoader};
use crate::graphql::loaders::content::global::themegroup::{DraftThemeGroupLoader, ThemeGroupLoader};
use crate::graphql::loaders::content::global::user::UserLoader;
use crate::graphql::loaders::content::global::video::VideoLoader;
use crate::graphql::loaders::content::series::series_anime::SeriesAnimeLoader;
use crate::graphql::loaders::content::song::song_resources::SongResourcesLoader;
use crate::graphql::loaders::content::song::song_staffs::SongStaffsLoader;
use crate::graphql::loaders::content::song::song_themes::SongThemesLoader;
use crate::graphql::loaders::content::studio::studio_anime::StudioAnimeLoader;
use crate::graphql::loaders::content::studio::studio_images::StudioImagesLoader;
use crate::graphql::loaders::content::studio::studio_resources::StudioResourcesLoader;
use crate::graphql::loaders::content::submissions::{AnimeSubmissionComparisonLoader, AnimeSubmissionEdgeLoader};
use crate::graphql::loaders::content::theme::theme_entries::ThemeEntriesLoader;
use crate::graphql::loaders::content::theme::theme_staffs::ThemeStaffsLoader;
use crate::graphql::loaders::content::video::video_entries::VideoThemeEntriesLoader;
use crate::graphql::loaders::content::video::video_script::VideoScriptLoader;
use crate::graphql::loaders::content::video::video_tracks::VideoTracksLoader;
use crate::graphql::loaders::list::playlist::playlist_tracks_count::PlaylistTracksCountLoader;
use crate::graphql::mutation::Mutation;
use crate::http::middleware::CanBypass;

pub type SharedDataLoader<L> = Arc<DataLoader<L, NoCache>>;

fn loader<L>(loader: L, can_bypass: CanBypass) -> SharedDataLoader<L>
where
    L: Send + Sync + 'static,
{
    let config = config::config();
    let config = config.section::<GraphqlConfig>();

    let delay = if can_bypass.0 {
        config.dataloader_delay_ms_internal
    } else {
        config.dataloader_delay_ms
    };

    let loader = DataLoader::new(loader, laravel::task::spawn)
        .delay(Duration::from_millis(delay))
        .max_batch_size(config.dataloader_max_batch_size);

    Arc::new(loader)
}

pub trait RegisterLoaders {
    fn register_loaders(self, can_bypass: CanBypass) -> Self;
}

impl<Query> RegisterLoaders for SchemaBuilder<Query, Mutation, EmptySubscription> {
    fn register_loaders(self, can_bypass: CanBypass) -> Self {
        self
            // Global
            .data(loader(AnimeLoader {}, can_bypass))
            .data(loader(ArtistLoader {}, can_bypass))
            .data(loader(ArtistMemberModelLoader {}, can_bypass))
            .data(loader(AudioLoader {}, can_bypass))
            .data(loader(EntryLoader {}, can_bypass))
            .data(loader(ImageLoader {}, can_bypass))
            .data(loader(PageLoader {}, can_bypass))
            .data(loader(PlaylistLoader {}, can_bypass))
            .data(loader(ResourceLoader {}, can_bypass))
            .data(loader(SeriesLoader {}, can_bypass))
            .data(loader(SongLoader {}, can_bypass))
            .data(loader(SongStaffLoader {}, can_bypass))
            .data(loader(StudioLoader {}, can_bypass))
            .data(loader(SynonymLoader {}, can_bypass))
            .data(loader(ThemeLoader {}, can_bypass))
            .data(loader(ThemeStaffModelLoader {}, can_bypass))
            .data(loader(ThemeGroupLoader {}, can_bypass))
            .data(loader(UserLoader {}, can_bypass))
            .data(loader(VideoLoader {}, can_bypass))
            .data(loader(AnimeSeriesModelLoader {}, can_bypass))
            .data(loader(AnimeStudioModelLoader {}, can_bypass))
            // Drafts
            .data(loader(DraftAnimeLoader {}, can_bypass))
            .data(loader(DraftArtistLoader {}, can_bypass))
            .data(loader(DraftEntryLoader {}, can_bypass))
            .data(loader(DraftSongLoader {}, can_bypass))
            .data(loader(DraftSeriesLoader {}, can_bypass))
            .data(loader(DraftStudioLoader {}, can_bypass))
            .data(loader(DraftThemeLoader {}, can_bypass))
            .data(loader(DraftThemeGroupLoader {}, can_bypass))
            .data(loader(DraftResourceLoader {}, can_bypass))
            .data(loader(DraftSynonymLoader {}, can_bypass))
            .data(loader(DraftImageLoader {}, can_bypass))
            // General
            .data(loader(UserPlaylistsLoader {}, can_bypass))
            .data(loader(UserRatingsLoader {}, can_bypass))
            .data(loader(UserRolesLoader {}, can_bypass))
            .data(loader(UserWatchHistoryLoader {}, can_bypass))
            .data(loader(UserFavoritesLoader {}, can_bypass))
            .data(loader(UserAnimeSubmissionsLoader {}, can_bypass))
            .data(loader(ThemesLoader {}, can_bypass))
            .data(loader(ThemeEntriesLoader {}, can_bypass))
            .data(loader(EntryVideosLoader {}, can_bypass))
            .data(loader(AnimeResourcesLoader {}, can_bypass))
            .data(loader(AnimeImagesLoader {}, can_bypass))
            .data(loader(AnimeSeriesLoader {}, can_bypass))
            .data(loader(AnimeStudiosLoader {}, can_bypass))
            .data(loader(AnimeSynonymsLoader {}, can_bypass))
            .data(loader(ArtistSynonymsLoader {}, can_bypass))
            .data(loader(ArtistResourcesLoader {}, can_bypass))
            .data(loader(ArtistImagesLoader {}, can_bypass))
            .data(loader(ArtistGroupsLoader {}, can_bypass))
            .data(loader(ArtistMembersLoader {}, can_bypass))
            .data(loader(ArtistSongStaffsLoader {}, can_bypass))
            .data(loader(ArtistMemberSongStaffsLoader {}, can_bypass))
            .data(loader(ArtistThemeStaffsLoader {}, can_bypass))
            .data(loader(SeriesAnimeLoader {}, can_bypass))
            .data(loader(SongResourcesLoader {}, can_bypass))
            .data(loader(SongThemesLoader {}, can_bypass))
            .data(loader(SongStaffsLoader {}, can_bypass))
            .data(loader(StudioAnimeLoader {}, can_bypass))
            .data(loader(StudioResourcesLoader {}, can_bypass))
            .data(loader(StudioImagesLoader {}, can_bypass))
            .data(loader(ThemeStaffsLoader {}, can_bypass))
            .data(loader(VideoThemeEntriesLoader {}, can_bypass))
            .data(loader(VideoScriptLoader {}, can_bypass))
            .data(loader(VideoTracksLoader {}, can_bypass))
            .data(loader(PlaylistTracksCountLoader {}, can_bypass))
            // Submissions
            .data(loader(AnimeSubmissionComparisonLoader {}, can_bypass))
            .data(loader(AnimeSubmissionEdgeLoader, can_bypass))
    }
}
