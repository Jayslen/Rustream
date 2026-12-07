use crate::routes::{Title, TitleImages};
use library::get_config;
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

    pub fn get_title(&self, id: &String) -> Result<Title, rusqlite::Error> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, type, plot, release_year FROM titles WHERE id = ?")?;
        let title = stmt.query_row([id], |row| {
            Ok(Title {
                id: row.get(0)?,
                titlte: row.get(1)?,
                media_type: row.get(2)?,
                plot: row.get(3)?,
                release_year: row.get(4)?,
                images: None, // Initialize images as None; you can fetch them separately if needed
            })
        })?;
        Ok(title)
    }

    pub fn get_images(
        &self,
        title_id: &String,
    ) -> Result<Vec<TitleImages>, Box<dyn std::error::Error>> {
        let mut smt = self.conn.prepare(
            "SELECT
                i.id,
                i.path,
                ti.image_type
            FROM title_images AS ti JOIN images AS i
                ON i.id = ti.image_id
                WHERE ti.title_id = ?",
        )?;

        let images = smt
            .query_map([title_id], |row| {
                Ok(TitleImages {
                    id: row.get(0)?,
                    path: row.get(1)?,
                    image_type: row.get(2)?,
                })
            })?
            .collect::<Result<Vec<TitleImages>, rusqlite::Error>>()?;

        Ok(images)
    }
}

#[derive(Deserialize, Debug)]
pub struct MediaFile {
    id: String,
    pub path: String,
    pub file_size: u32,
}
