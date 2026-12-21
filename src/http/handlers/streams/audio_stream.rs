use std::collections::HashMap;

use laravel::axum::extract::Query;
use laravel::config::Section;
use laravel::prelude::*;

use crate::actions::stream::nginx_stream::{Disposition, NginxStream, Streamable};
use crate::config::media::MediaConfig;
use crate::models::content::Audio;

pub async fn show(
    Params(basename): Params<String>,
    Query(query): Query<HashMap<String, String>>,
    config: Section<MediaConfig>,
) -> laravel::Result<Response> {
    let audio = Audio::query()
        .filter(Audio::basename.eq(basename))
        .first_or_fail()
        .await?;

    let disposition = if query.contains_key("download") {
        Disposition::Attachment
    } else {
        Disposition::Inline
    };

    NginxStream::stream(
        &Streamable {
            disk: config.audio_disks[0].as_str(),
            path: &audio.path,
            basename: &audio.basename,
            mimetype: &audio.mimetype,
            nginx_redirect: &config.audio_nginx_redirect,
        },
        disposition,
    )
    .await
}
