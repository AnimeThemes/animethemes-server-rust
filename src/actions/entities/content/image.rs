use std::collections::{HashMap, HashSet};
use std::io::Read;

use async_graphql::{InputObject, OneofObject};
use imagesize::{Compression, ImageResult, ImageSize, ImageType};
use laravel::auth::Authorizable;
use laravel::model::{MorphType, create};
use laravel::validation::__private::{Decoded, Project, ProjectContext, project_json};
use laravel::validation::{InputValue, Validate};
use laravel::{config, storage};
use laravel_sortable::Sortable;
use serde::{Deserialize, Serialize};

use crate::AppError;
use crate::actions::entities::content::submissions::{ensure_pending, save_change, submission};
use crate::actions::storage::{MEGABYTE, TemporaryFile, dirname, invalid, join, put_file_to_disks};
use crate::config::media::MediaConfig;
use crate::enums::SubmissionChangeStatus;
use crate::enums::content::ImageFacet;
use crate::jobs::CreateSmallCoverJob;
use crate::models::auth::User;
use crate::models::content::{Anime, Artist, DraftImage, Image, Studio, Submission, SubmissionChange};
use crate::policies::content::image::ImagePolicy;
use crate::policies::user::submission::SubmissionPolicy;

pub const MAX_IMAGE_SIZE: u64 = 10 * MEGABYTE;
const MAX_IMAGE_DIMENSION: usize = 8000;
const MIN_IMAGE_DIMENSION: usize = 50;
const MAX_SUBMISSION_IMAGES: usize = 20;

#[derive(OneofObject, Copy, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImageableType {
    Anime(u64),
    Artist(u64),
    Studio(u64),
}

impl Project for ImageableType {
    fn project<'a>(&'a self, _raw: Option<&'a InputValue>, _ctx: &ProjectContext) -> Decoded<'a> {
        project_json(self)
    }
}

impl ImageableType {
    fn directory(self) -> &'static str {
        match self {
            Self::Anime(_) => "anime",
            Self::Artist(_) => "artist",
            Self::Studio(_) => "studio",
        }
    }

    fn morph(self) -> (MorphType<crate::models::content::ImageableType>, u64) {
        match self {
            Self::Anime(id) => (MorphType::of::<Anime>(), id),
            Self::Artist(id) => (MorphType::of::<Artist>(), id),
            Self::Studio(id) => (MorphType::of::<Studio>(), id),
        }
    }

    fn allows_many(self) -> bool {
        matches!(self, Self::Artist(_))
    }

    async fn ensure_exists(self) -> Result<(), AppError> {
        match self {
            Self::Anime(id) => drop(Anime::find_or_fail(id).await?),
            Self::Artist(id) => drop(Artist::find_or_fail(id).await?),
            Self::Studio(id) => drop(Studio::find_or_fail(id).await?),
        }

        Ok(())
    }
}

#[derive(InputObject, Validate)]
#[graphql(name = "UploadImageInput")]
pub struct UploadImageInput {
    pub submission_id: Option<u64>,

    pub entity: Option<ImageableType>,

    pub submission_entity: Option<ImageableType>,
}

#[derive(InputObject, Validate)]
#[graphql(name = "PublishImageSubmissionInput")]
pub struct PublishImageSubmissionInput {
    #[validate(exists(DraftImage::id))]
    pub image_submission_id: u64,

    pub entity: ImageableType,
}

#[derive(InputObject, Validate)]
#[graphql(name = "ReorderImagesInput")]
pub struct ReorderImagesInput {
    pub entity: ImageableType,

    #[validate(min_items(1), max_items(100))]
    pub image_ids: Vec<u64>,
}

struct InspectedImage {
    extension: &'static str,
    mimetype: &'static str,
}

fn inspect(file: &TemporaryFile) -> Result<InspectedImage, AppError> {
    let mut header = [0u8; 64];
    let mut reader = std::fs::File::open(&file.path)?;
    let read = reader.read(&mut header)?;

    inspect_image(&header[..read], || imagesize::size(&file.path))
}

fn inspect_image(
    header: &[u8],
    dimensions: impl FnOnce() -> ImageResult<ImageSize>,
) -> Result<InspectedImage, AppError> {
    let unsupported = || invalid("file", "The file must be a JPEG, PNG, WebP or AVIF image.");

    let (extension, mimetype) = match imagesize::image_type(header).map_err(|_| unsupported())? {
        ImageType::Jpeg => ("jpg", "image/jpeg"),
        ImageType::Png => ("png", "image/png"),
        ImageType::Webp => ("webp", "image/webp"),
        ImageType::Heif(Compression::Av1) => ("avif", "image/avif"),
        _ => return Err(unsupported()),
    };

    let size = dimensions().map_err(|_| unsupported())?;

    if size.width < MIN_IMAGE_DIMENSION || size.height < MIN_IMAGE_DIMENSION {
        return Err(invalid(
            "file",
            format!("The image must be at least {MIN_IMAGE_DIMENSION}x{MIN_IMAGE_DIMENSION} pixels."),
        ));
    }

    if size.width > MAX_IMAGE_DIMENSION || size.height > MAX_IMAGE_DIMENSION {
        return Err(invalid(
            "file",
            format!("The image must not be larger than {MAX_IMAGE_DIMENSION}x{MAX_IMAGE_DIMENSION} pixels."),
        ));
    }

    Ok(InspectedImage { extension, mimetype })
}

fn facet_directory(facet: ImageFacet) -> &'static str {
    match facet {
        ImageFacet::SmallCover => "small-cover",
        ImageFacet::LargeCover => "large-cover",
        ImageFacet::Grill => "grill",
        ImageFacet::Document => "document",
        ImageFacet::Avatar => "avatar",
        ImageFacet::Banner => "banner",
    }
}

fn random_name(extension: &str) -> String {
    format!("{}.{extension}", laravel::str::random(40))
}

pub fn sibling_facet_path(path: &str, facet: ImageFacet, extension: &str) -> String {
    let entity_directory = dirname(dirname(path));

    join(&join(entity_directory, facet_directory(facet)), &random_name(extension))
}

pub struct UploadImageAction;

impl UploadImageAction {
    pub async fn backfill_anime_cover(anime_id: u64, bytes: Vec<u8>) -> Result<Option<u64>, AppError> {
        let image = inspect_image(&bytes, || imagesize::blob_size(&bytes))?;

        let entity = ImageableType::Anime(anime_id);

        let (imageable_type, imageable_id) = entity.morph();

        let path = join(
            &join(entity.directory(), facet_directory(ImageFacet::LargeCover)),
            &random_name(image.extension),
        );

        let tx = laravel::db::begin().await?;

        Anime::query()
            .filter(Anime::id.eq(anime_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        if Image::query()
            .filter(Image::imageable_type.eq(imageable_type))
            .filter(Image::imageable_id.eq(imageable_id))
            .filter(Image::facet.eq(ImageFacet::LargeCover))
            .exists()
            .await?
        {
            tx.commit().await?;
            return Ok(None);
        }

        let config = config();
        let disk = storage::disk(&config.section::<MediaConfig>().image_disk)?;

        disk.put(&path, bytes).await?;

        let result = async {
            let cover = create!(Image {
                facet: ImageFacet::LargeCover,
                path: path.clone(),
                imageable_type: Some(imageable_type),
                imageable_id: Some(imageable_id),
            })
            .await?;

            tx.commit().await?;

            Ok::<_, laravel::Error>(Some(cover.id))
        }
        .await;

        if result.is_err()
            && let Err(error) = disk.delete(&path).await
        {
            laravel::report(error);
        }

        Ok(result?)
    }

    pub async fn upload(file: TemporaryFile, input: UploadImageInput, user: &User) -> Result<u64, AppError> {
        input.validate().await?;

        let image = inspect(&file)?;

        if input.submission_id.is_some() || !user.can(SubmissionPolicy::create_direct_entities, ()).await? {
            return Self::save_submission(file, image, input, user).await;
        }

        let entity = input
            .entity
            .ok_or_else(|| invalid("entity", "The entity field is required."))?;

        user.authorize(ImagePolicy::create, ()).await?;

        entity.ensure_exists().await?;

        let config = config().section::<MediaConfig>().clone();
        let path = join(
            &join(entity.directory(), facet_directory(ImageFacet::LargeCover)),
            &random_name(image.extension),
        );

        put_file_to_disks(&[config.image_disk.clone()], &path, &file.path).await?;

        let result = async {
            let tx = laravel::db::begin().await?;

            let image = Self::attach(entity, &path).await?;

            tx.commit().await?;

            Ok::<u64, AppError>(image.id)
        }
        .await;

        if result.is_err() {
            if let Err(error) = storage::disk(&config.image_disk)?.delete(&path).await {
                laravel::report(error);
            }
        }

        result
    }

    async fn save_submission(
        file: TemporaryFile,
        image: InspectedImage,
        input: UploadImageInput,
        user: &User,
    ) -> Result<u64, AppError> {
        let config = config().section::<MediaConfig>().clone();

        let tx = laravel::db::begin().await?;

        let submission = submission(input.submission_id, user).await?;

        let existing = SubmissionChange::query()
            .filter(SubmissionChange::submission_id.eq(submission.id))
            .filter(SubmissionChange::target_type.eq(MorphType::of::<Image>()))
            .get()
            .await?;

        if existing.len() >= MAX_SUBMISSION_IMAGES {
            return Err(AppError::ForbiddenWithMessage(format!(
                "A submission may not have more than {MAX_SUBMISSION_IMAGES} images."
            )));
        }

        let mut edge = SubmissionChange::create();

        edge = match input.entity {
            Some(ImageableType::Artist(id)) => edge.artist_id(Some(id)),
            Some(ImageableType::Studio(id)) => edge.studio_id(Some(id)),
            Some(ImageableType::Anime(_)) | None => edge,
        };

        edge = match input.submission_entity {
            Some(ImageableType::Artist(id)) => edge.artist_submission_id(Some(id)),
            Some(ImageableType::Studio(id)) => edge.studio_submission_id(Some(id)),
            Some(ImageableType::Anime(_)) | None => edge,
        };

        let path = join(&format!("submissions/{}", submission.id), &random_name(image.extension));

        put_file_to_disks(&[config.image_submission_disk.clone()], &path, &file.path).await?;

        let result = async {
            let draft = DraftImage::create()
                .submission_id(submission.id)
                .facet(Some(ImageFacet::LargeCover))
                .path(Some(path.clone()))
                .mimetype(Some(image.mimetype.to_owned()))
                .await?;

            save_change::<Image>(&submission, None, None, edge.image_submission_id(Some(draft.id))).await?;

            tx.commit().await?;

            Ok::<u64, AppError>(draft.id)
        }
        .await;

        if result.is_err() {
            if let Err(error) = storage::disk(&config.image_submission_disk)?.delete(&path).await {
                laravel::report(error);
            }
        }

        result
    }

    pub async fn publish(input: PublishImageSubmissionInput, user: &User) -> Result<u64, AppError> {
        input.validate().await?;

        user.authorize(SubmissionPolicy::create_direct_entities, ()).await?;
        user.authorize(ImagePolicy::create, ()).await?;

        let config = config().section::<MediaConfig>().clone();

        let tx = laravel::db::begin().await?;

        let mut change = SubmissionChange::query()
            .filter(SubmissionChange::image_submission_id.eq(input.image_submission_id))
            .filter(SubmissionChange::target_type.eq(MorphType::of::<Image>()))
            .with(SubmissionChange::image_submission)
            .first_or_fail()
            .await?;

        let submission = Submission::query()
            .filter(Submission::id.eq(change.submission_id))
            .lock_for_update()
            .first_or_fail()
            .await?;

        user.authorize(SubmissionPolicy::review, &submission).await?;

        ensure_pending(change.status)?;

        let mut draft = change.image_submission.as_ref().cloned().ok_or(AppError::NotFound)?;

        let source = draft.path.clone().ok_or(AppError::NotFound)?;

        input.entity.ensure_exists().await?;

        let extension = source.rsplit_once('.').map_or("jpg", |(_, extension)| extension);
        let path = join(
            &join(input.entity.directory(), facet_directory(ImageFacet::LargeCover)),
            &random_name(extension),
        );

        storage::disk(&config.image_submission_disk)?
            .move_to_disk_as(&storage::disk(&config.image_disk)?, &source, &path)
            .await?;

        draft.update().path(Some(path.clone())).await?;

        let image = Self::attach(input.entity, &path).await?;

        change
            .update()
            .status(SubmissionChangeStatus::Accepted)
            .target_id(Some(image.id))
            .await?;

        tx.commit().await?;

        Ok(image.id)
    }

    async fn attach(entity: ImageableType, path: &str) -> Result<Image, AppError> {
        let (imageable_type, imageable_id) = entity.morph();

        if !entity.allows_many() {
            let images = Image::query()
                .filter(Image::imageable_type.eq(imageable_type))
                .filter(Image::imageable_id.eq(imageable_id))
                .filter(Image::facet.is_in([ImageFacet::LargeCover, ImageFacet::SmallCover]))
                .get()
                .await?;

            for image in images {
                image.delete().await?;
            }
        }

        let image = Image::create()
            .facet(ImageFacet::LargeCover)
            .path(path.to_owned())
            .imageable_type(Some(imageable_type))
            .imageable_id(Some(imageable_id))
            .await?;

        CreateSmallCoverJob { image_id: image.id }.dispatch().await?;

        Ok(image)
    }

    pub async fn delete(image: Image, _user: &User) -> Result<(), AppError> {
        let tx = laravel::db::begin().await?;

        if image.facet == ImageFacet::LargeCover {
            let small_covers = Image::query()
                .filter(Image::imageable_type.eq(image.imageable_type))
                .filter(Image::imageable_id.eq(image.imageable_id))
                .filter(Image::facet.eq(ImageFacet::SmallCover))
                .filter(Image::depth.eq(image.depth))
                .get()
                .await?;

            for small_cover in small_covers {
                small_cover.delete().await?;
            }
        }

        image.delete().await?;

        tx.commit().await?;

        Ok(())
    }

    pub async fn reorder(input: ReorderImagesInput, user: &User) -> Result<(), AppError> {
        input.validate().await?;

        user.authorize(ImagePolicy::reorder, ()).await?;

        let (imageable_type, imageable_id) = input.entity.morph();

        let tx = laravel::db::begin().await?;

        let images = Image::query()
            .filter(Image::imageable_type.eq(imageable_type))
            .filter(Image::imageable_id.eq(imageable_id))
            .filter(Image::facet.is_in([ImageFacet::LargeCover, ImageFacet::SmallCover]))
            .lock_for_update()
            .get()
            .await?;

        let large_covers: HashMap<u64, i64> = images
            .iter()
            .filter(|image| image.facet == ImageFacet::LargeCover)
            .map(|image| (image.id, image.depth))
            .collect();

        let requested: HashSet<u64> = input.image_ids.iter().copied().collect();

        if requested.len() != input.image_ids.len() || requested != large_covers.keys().copied().collect() {
            return Err(invalid(
                "imageIds",
                "The images must contain every large cover of the entity.",
            ));
        }

        let small_covers: HashMap<i64, u64> = images
            .iter()
            .filter(|image| image.facet == ImageFacet::SmallCover)
            .map(|image| (image.depth, image.id))
            .collect();

        let small_cover_order: Vec<u64> = input
            .image_ids
            .iter()
            .filter_map(|id| small_covers.get(&large_covers[id]).copied())
            .collect();

        Image::set_new_order(input.image_ids.clone(), 1, None).await?;

        let paired: HashSet<u64> = small_cover_order.iter().copied().collect();
        let orphans = small_covers.values().copied().filter(|id| !paired.contains(id));
        let small_cover_order: Vec<u64> = small_cover_order.iter().copied().chain(orphans).collect();

        Image::set_new_order(small_cover_order, 1, None).await?;

        tx.commit().await?;

        Ok(())
    }
}
