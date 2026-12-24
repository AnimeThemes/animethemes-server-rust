use laravel::config::Section;
use laravel::queue::{Queueable, job};
use laravel::storage;

use crate::actions::entities::content::image::{MAX_IMAGE_SIZE, sibling_facet_path};
use crate::actions::storage::{TemporaryFile, ffmpeg, put_file_to_disks};
use crate::config::media::MediaConfig;
use crate::enums::content::ImageFacet;
use crate::models::content::Image;

pub const SMALL_COVER_WIDTH: u32 = 100;
pub const SMALL_COVER_HEIGHT: u32 = 150;

#[derive(Queueable)]
pub struct CreateSmallCoverJob {
    pub image_id: u64,
}

#[job(
    queue = "optimize-image",
    tries = 3,
    backoff = 30.seconds(),
)]
impl CreateSmallCoverJob {
    async fn handle(self, config: Section<MediaConfig>) -> laravel::Result<()> {
        let Some(image) = Image::find(self.image_id).await? else {
            return Ok(());
        };

        if image.facet != ImageFacet::LargeCover {
            return Ok(());
        }

        let source = TemporaryFile::download(&config.image_disk, &image.path, MAX_IMAGE_SIZE).await?;

        let output = source.sibling("small-cover.avif");

        let filter = format!(
            "scale={SMALL_COVER_WIDTH}:{SMALL_COVER_HEIGHT}:force_original_aspect_ratio=increase,crop={SMALL_COVER_WIDTH}:{SMALL_COVER_HEIGHT}"
        );

        ffmpeg(vec![
            "-i".into(),
            source.path.clone().into_os_string(),
            "-vf".into(),
            filter.into(),
            "-frames:v".into(),
            "1".into(),
            "-c:v".into(),
            "libaom-av1".into(),
            "-still-picture".into(),
            "1".into(),
            "-crf".into(),
            "30".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            output.clone().into_os_string(),
        ])
        .await?;

        let path = sibling_facet_path(&image.path, ImageFacet::SmallCover, "avif");

        put_file_to_disks(&[config.image_disk.clone()], &path, &output).await?;

        let result = async {
            let tx = laravel::db::begin().await?;

            let existing = Image::query()
                .filter(Image::imageable_type.eq(image.imageable_type))
                .filter(Image::imageable_id.eq(image.imageable_id))
                .filter(Image::facet.eq(ImageFacet::SmallCover))
                .filter(Image::depth.eq(image.depth))
                .get()
                .await?;

            let mut replaced = Vec::new();

            for small_cover in existing {
                replaced.push(small_cover.path.clone());
                small_cover.delete().await?;
            }

            let mut small_cover = Image::create()
                .facet(ImageFacet::SmallCover)
                .path(path.clone())
                .imageable_type(image.imageable_type)
                .imageable_id(image.imageable_id)
                .await?;

            small_cover.update().depth(image.depth).await?;

            tx.commit().await?;

            Ok::<Vec<String>, laravel::Error>(replaced)
        }
        .await;

        let disk = storage::disk(&config.image_disk)?;

        match result {
            Ok(replaced) => {
                for path in replaced {
                    if let Err(error) = disk.delete(&path).await {
                        laravel::report(error);
                    }
                }

                Ok(())
            }
            Err(error) => {
                if let Err(error) = disk.delete(&path).await {
                    laravel::report(error);
                }

                Err(error)
            }
        }
    }
}
