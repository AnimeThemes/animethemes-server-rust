use laravel::http::client::reqwest::Url;

pub mod audio_stream;
pub mod script_download;
pub mod video_stream;

pub fn public_link(link: String, domain: Option<&str>) -> laravel::Result<String> {
    let app_url = Url::parse(laravel::config().app.url.as_str())?;

    let mut url = Url::parse(&link)?;

    if domain.is_none() {
        url.set_host(app_url.host_str())?;
    }

    url.set_scheme(app_url.scheme())
        .map_err(|()| laravel::Error::msg("The link scheme could not be changed."))?;

    url.set_port(app_url.port())
        .map_err(|()| laravel::Error::msg("The link port could not be changed."))?;

    Ok(url.into())
}
