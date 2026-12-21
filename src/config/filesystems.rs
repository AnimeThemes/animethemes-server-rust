use laravel::config::filesystems::{Filesystems, LocalDisk, S3Disk};
use laravel::config::{self, Env};

#[config::section]
pub fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    if let Some(disk) = s3_disk(env, "IMAGE") {
        filesystems.add_disk("images", disk);
    }

    if let Some(disk) = s3_disk(env, "IMAGE_SUBMISSION") {
        filesystems.add_disk("images_submission", disk);
    }

    if let Some(disk) = s3_disk(env, "AUDIO_NYC") {
        filesystems.add_disk("audios_nyc", disk);
    }

    if let Some(disk) = s3_disk(env, "VIDEO_NYC") {
        filesystems.add_disk("videos_nyc", disk);
    }

    if let Some(disk) = s3_disk(env, "DUMP") {
        filesystems.add_disk("dump", disk);
    }

    if let Some(disk) = s3_disk(env, "SCRIPT") {
        filesystems.add_disk("script", disk);
    }

    filesystems.add_disk("local", LocalDisk::new("storage/app"));

    filesystems.add_disk(
        "images_local",
        LocalDisk::new("storage/app/images").mount("/storage/images"),
    );

    filesystems.add_disk(
        "images_submission_local",
        LocalDisk::new("storage/app/images-submission").mount("/storage/images-submission"),
    );

    filesystems.add_disk(
        "audios_local",
        LocalDisk::new("storage/app/audios").mount("/storage/audios"),
    );

    filesystems.add_disk(
        "videos_local",
        LocalDisk::new("storage/app/videos").mount("/storage/videos"),
    );

    filesystems.add_disk(
        "dumps_local",
        LocalDisk::new("storage/app/dumps").mount("/storage/dumps"),
    );

    filesystems.add_disk(
        "scripts_local",
        LocalDisk::new("storage/app/scripts").mount("/storage/scripts"),
    );

    filesystems
}

fn s3_disk(env: &Env, prefix: &str) -> Option<S3Disk> {
    let get = |key: &str| {
        env.get::<String>(&format!("{prefix}_{key}"))
            .filter(|value| !value.trim().is_empty())
    };

    let bucket = get("BUCKET");

    if bucket.is_none() {
        return None;
    }

    let mut disk = S3Disk::new(
        bucket.unwrap_or_default(),
        get("DEFAULT_REGION").expect("Missing S3 region"),
    );

    if let Some(endpoint) = get("ENDPOINT") {
        disk = disk.endpoint(endpoint);
    }

    if let Some(url) = get("URL") {
        disk = disk.public_url(url);
    }

    match (get("ACCESS_KEY_ID"), get("SECRET_ACCESS_KEY")) {
        (Some(key), Some(secret)) => {
            disk = disk.credentials(key, secret);
        }
        (None, None) => {
            // Use the default AWS credential chain.
        }
        _ => panic!("Incomplete S3 credentials for {prefix}"),
    }

    if env.get::<bool>(&format!("{prefix}_PATH_STYLE")).unwrap_or(false) {
        disk = disk.path_style();
    }

    Some(disk)
}
