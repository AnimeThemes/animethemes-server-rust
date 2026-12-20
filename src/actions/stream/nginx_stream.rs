use laravel::config::filesystems::DiskConfig;
use laravel::http::client::reqwest::Url;
use laravel::prelude::*;
use laravel::storage;

pub struct Streamable<'a> {
    pub disk: &'a str,
    pub path: &'a str,
    pub basename: &'a str,
    pub mimetype: &'a str,
    pub nginx_redirect: &'a str,
}

#[derive(Debug, Clone, Copy)]
pub enum Disposition {
    Inline,
    Attachment,
}

impl Disposition {
    fn as_str(self) -> &'static str {
        match self {
            Self::Inline => "inline",
            Self::Attachment => "attachment",
        }
    }

    fn filename(self, basename: &str) -> String {
        let ascii: String = basename
            .chars()
            .map(|c| match c {
                c if c.is_ascii_alphanumeric() => c,
                '.' | '-' | '_' => c,
                _ => '_',
            })
            .collect();

        let encoded: String = basename
            .bytes()
            .map(|byte| {
                if byte.is_ascii_alphanumeric() {
                    char::from(byte).to_string()
                } else {
                    format!("%{byte:02X}")
                }
            })
            .collect();

        format!(
            "{}; filename=\"{}\"; filename*=UTF-8''{}",
            self.as_str(),
            ascii,
            encoded,
        )
    }
}

pub struct NginxStream;

impl NginxStream {
    pub async fn stream(file: &Streamable<'_>, disposition: Disposition) -> laravel::Result<Response> {
        let is_local = matches!(
            laravel::config().filesystems.disks.get(file.disk),
            Some(DiskConfig::Local(_))
        );

        if is_local {
            let disk = storage::disk(file.disk)?;

            let response = match disposition {
                Disposition::Inline => disk.response(file.path)?,
                Disposition::Attachment => disk.download(file.path)?,
            };

            return Ok(response.name(file.basename).content_type(file.mimetype).into_response());
        }

        let signed_url = storage::disk(file.disk)?.temporary_url(file.path, 5.minutes()).await?;

        let url = Url::parse(&signed_url)?;

        if url.scheme() != "https"
            || url.port().is_some()
            || url.fragment().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return Err(laravel::Error::msg("Unsupported signed URL"));
        }

        let host = url
            .host_str()
            .ok_or_else(|| laravel::Error::msg("Signed URL without host"))?;

        // Reject S3 URLs requiring additional signed headers.
        if url
            .query_pairs()
            .any(|(key, value)| key == "X-Amz-SignedHeaders" && value != "host")
        {
            return Err(laravel::Error::msg("Signed GET requires additional headers"));
        }

        let mut redirect = format!(
            "{}/https/{}{}",
            file.nginx_redirect.trim_end_matches('/'),
            host,
            url.path(),
        );

        if let Some(query) = url.query() {
            redirect.push('?');
            redirect.push_str(query);
        }

        Ok(().with_headers([
            ("accept-ranges", "bytes"),
            ("content-type", file.mimetype),
            ("content-disposition", &disposition.filename(file.basename)),
            ("x-accel-redirect", &redirect),
        ]))
    }
}
