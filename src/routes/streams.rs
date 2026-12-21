use laravel::feature::RequireFeature;
use laravel::prelude::*;

use crate::config::media::MediaConfig;
use crate::features::{allow_audio_streams, allow_script_downloading, allow_video_streams};
use crate::http::handlers::streams::{audio_stream, script_download, video_stream};

pub fn routes(route: &mut Router, config: &MediaConfig) {
    let audio_path = format!(
        "/{}/{{basename}}",
        config.audio_path.as_deref().unwrap_or_default().trim_matches('/')
    );

    let video_path = format!(
        "/{}/{{basename}}",
        config.video_path.as_deref().unwrap_or_default().trim_matches('/')
    );

    let script_path = format!(
        "/{}/{{id}}",
        config.script_path.as_deref().unwrap_or_default().trim_matches('/')
    );

    let audio_path = audio_path.replace("//", "/");
    let video_path = video_path.replace("//", "/");
    let script_path = script_path.replace("//", "/");

    let audio_routes = |route: &mut Router| {
        route
            .get(&audio_path, audio_stream::show)
            .middleware(RequireFeature::new(allow_audio_streams));
    };

    let video_routes = |route: &mut Router| {
        route
            .get(&video_path, video_stream::show)
            .middleware(RequireFeature::new(allow_video_streams));
    };

    let script_routes = |route: &mut Router| {
        route
            .get(&script_path, script_download::show)
            .middleware(RequireFeature::new(allow_script_downloading));
    };

    match config.audio_domain.as_deref() {
        Some(host) => route.domain(host).group(audio_routes),
        None => audio_routes(route),
    };

    match config.video_domain.as_deref() {
        Some(host) => route.domain(host).group(video_routes),
        None => video_routes(route),
    };

    match config.script_domain.as_deref() {
        Some(host) => route.domain(host).group(script_routes),
        None => script_routes(route),
    };
}
