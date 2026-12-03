use library::{get_config, structs::MediaEntry};
use serde::Deserialize;

pub struct Database {
    conn: rusqlite::Connection,
}

impl Database {
    pub fn new() -> Self {
        let config = get_config();
        let conn = rusqlite::Connection::open(&config.database_path).unwrap();
        Database { conn }
    }

    pub fn get_media(&self, id: &String) -> Result<MediaFile, Box<dyn std::error::Error>> {
        let mut stmt = self
            .conn
            .prepare("SELECT media_file_id FROM movies WHERE title_id = ?")?;
        let file = stmt.query_row([id], |row| row.get::<_, String>(0))?;

        let mut stmt = self
            .conn
            .prepare("SELECT id, path, file_size FROM media_files WHERE id = ?")?;
        let media_file = stmt.query_row([file], |row| {
            Ok(MediaFile {
                id: row.get(0)?,
                path: row.get(1)?,
                file_size: row.get(2)?,
            })
        })?;
        Ok(media_file)
    }
}

#[derive(Deserialize, Debug)]
pub struct MediaFile {
    id: String,
    pub path: String,
    pub file_size: u32,
}
