use laravel::http::client::reqwest::Client;

use crate::actions::entities::content::image::MAX_IMAGE_SIZE;

pub async fn download_from_url(client: &Client, url: &str) -> laravel::Result<Vec<u8>> {
    let mut response = client.get(url).send().await?.error_for_status()?;
    let mut bytes = Vec::new();

    while let Some(chunk) = response.chunk().await? {
        if (bytes.len() + chunk.len()) as u64 > MAX_IMAGE_SIZE {
            return Err(laravel::Error::msg("The image is larger than the image upload limit."));
        }

        bytes.extend_from_slice(&chunk);
    }

    Ok(bytes)
}
