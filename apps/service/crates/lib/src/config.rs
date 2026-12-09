use std::{env, path::PathBuf};

pub struct ImportConfig {
    pub storage_path: PathBuf,
    pub database_path: PathBuf,
}

impl ImportConfig {
    pub fn from_env() -> Self {
        let storage_path = env::var("RUSTREAM_STORAGE_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("/mnt/external-drive/streaming-service"));

        let database_path = env::var("RUSTREAM_DATABASE_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                storage_path.join("/mnt/external-drive/streaming-service/streaming_service.db")
            });

        Self {
            storage_path,
            database_path,
        }
    }
}
