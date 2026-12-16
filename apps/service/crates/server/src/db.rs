use std::collections::HashMap;

use crate::routes::{Credit, Genre, ImageType, ShortTitle, Title, TitleImages};
use library::{get_config, structs::MediaType};
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use serde::Deserialize;

use crate::errors::database::DatabaseError;

#[derive(Clone)]
pub struct Database {
    pool: Pool<SqliteConnectionManager>,
}

impl Database {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let config = get_config();
        let manager = SqliteConnectionManager::file(&config.database_path);
        let pool = Pool::builder().max_size(5).build(manager)?;
        Ok(Self { pool })
    }

    pub fn get_image(&self, id: &str) -> Result<ImageFile, DatabaseError> {
        let conn = self.pool.get()?;
        let mut stmt = conn.prepare("SELECT path, mime_type FROM images WHERE id = ?")?;
        let image = stmt.query_row([id], |row| {
            Ok(ImageFile {
                path: row.get(0)?,
                mime_type: row.get(1)?,
            })
        })?;
        Ok(image)
    }

    pub fn get_media(&self, id: &String) -> Result<MediaFile, DatabaseError> {
        let conn = self.pool.get()?;

        let mut stmt = conn.prepare("SELECT media_file_id FROM movies WHERE title_id = ?")?;
        let file = stmt.query_row([id], |row| row.get::<_, String>(0))?;

        let mut stmt = conn.prepare("SELECT id, path, file_size FROM media_files WHERE id = ?")?;
        let media_file = stmt.query_row([file], |row| {
            Ok(MediaFile {
                id: row.get(0)?,
                path: row.get(1)?,
                file_size: row.get(2)?,
            })
        })?;
        Ok(media_file)
    }

    pub fn get_titles(
        &self,
        limit: u32,
        offset: u32,
        media_type: Option<MediaType>,
    ) -> Result<Vec<ShortTitle>, DatabaseError> {
        let conn = self.pool.get()?;
        let media_type_filter = match media_type {
            Some(MediaType::Movie) => "WHERE type = 'movie'",
            Some(MediaType::Series) => "WHERE type = 'series'",
            None => "",
        };
        let mut stmt = conn.prepare(&format!(
            "SELECT id, title, type, release_year FROM titles {} LIMIT ? OFFSET ?",
            media_type_filter
        ))?;
        let titles = stmt
            .query_map(rusqlite::params![limit, offset], |row| {
                Ok(ShortTitle {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    media_type: row.get(2)?,
                    release_year: row.get(3)?,
                    images: None,
                    genres: None,
                })
            })?
            .collect::<Result<Vec<ShortTitle>, r2d2_sqlite::rusqlite::Error>>()
            .map_err(DatabaseError::from)?;
        Ok(titles)
    }

    pub fn get_title(&self, id: &String) -> Result<Title, DatabaseError> {
        let conn = self.pool.get()?;
        let mut stmt =
            conn.prepare("SELECT id, title, type, plot, release_year FROM titles WHERE id = ?")?;
        let title = stmt.query_row([id], |row| {
            Ok(Title {
                id: row.get(0)?,
                title: row.get(1)?,
                media_type: row.get(2)?,
                plot: row.get(3)?,
                release_year: row.get(4)?,
                images: None,
                genres: None,
                credits: None,
            })
        })?;
        Ok(title)
    }

    pub fn get_random_title(&self) -> Result<Title, DatabaseError> {
        let conn = self.pool.get()?;
        let mut stmt = conn.prepare(
            "SELECT id, title, type, plot, release_year FROM titles ORDER BY RANDOM() LIMIT 1",
        )?;
        let title = stmt.query_row([], |row| {
            Ok(Title {
                id: row.get(0)?,
                title: row.get(1)?,
                media_type: row.get(2)?,
                plot: row.get(3)?,
                release_year: row.get(4)?,
                images: None,
                genres: None,
                credits: None,
            })
        })?;
        Ok(title)
    }

    pub fn get_credits(&self, title_id: &String) -> Result<Vec<Credit>, DatabaseError> {
        let conn = self.pool.get()?;
        let mut stmt = conn.prepare(
            "SELECT tc.person_id, p.name, tc.credit_type, tc.position
             FROM title_credits AS tc
             JOIN people AS p ON p.id = tc.person_id
             WHERE tc.title_id = ?
             ORDER BY tc.credit_type, tc.position, p.name",
        )?;
        let credits = stmt
            .query_map([title_id], |row| {
                Ok(Credit {
                    person_id: row.get(0)?,
                    name: row.get(1)?,
                    credit_type: row.get(2)?,
                    position: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<Credit>, r2d2_sqlite::rusqlite::Error>>()
            .map_err(DatabaseError::from)?;
        Ok(credits)
    }

    pub fn get_title_images(
        &self,
        title_ids: &[&String],
        image_type: Option<ImageType>,
        limit: Option<u32>,
        random: bool,
    ) -> Result<HashMap<String, Vec<TitleImages>>, DatabaseError> {
        if title_ids.is_empty() || limit == Some(0) {
            return Ok(HashMap::new());
        }

        let conn = self.pool.get()?;
        let placeholders = vec!["?"; title_ids.len()].join(", ");
        let order_by = if random {
            "RANDOM()"
        } else {
            "ti.is_primary DESC, ti.position, ti.created_at"
        };
        let query = format!(
            "SELECT title_id, id, path, image_type
             FROM (
                 SELECT
                     ti.title_id,
                     i.id,
                     i.path,
                     ti.image_type,
                     ROW_NUMBER() OVER (
                         PARTITION BY ti.title_id
                         ORDER BY {order_by}
                     ) AS image_rank
                 FROM title_images AS ti
                 JOIN images AS i ON i.id = ti.image_id
                 WHERE ti.title_id IN ({placeholders})
                   AND (? IS NULL OR ti.image_type = ?)
             )
             WHERE (? IS NULL OR image_rank <= ?)
             ORDER BY title_id, image_rank"
        );

        let image_type_param = parse_image_type_param(&image_type);
        let mut params = title_ids
            .iter()
            .map(|title_id| rusqlite::types::Value::Text((*title_id).clone()))
            .collect::<Vec<_>>();
        let type_param = image_type_param
            .map(|value| rusqlite::types::Value::Text(value.to_string()))
            .unwrap_or(rusqlite::types::Value::Null);
        let limit_param = limit
            .map(|value| rusqlite::types::Value::Integer(value as i64))
            .unwrap_or(rusqlite::types::Value::Null);
        params.extend([
            type_param.clone(),
            type_param,
            limit_param.clone(),
            limit_param,
        ]);

        let mut stmt = conn.prepare(&query)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(params), |row| {
            Ok((
                row.get::<_, String>(0)?,
                TitleImages {
                    id: row.get(1)?,
                    path: row.get(2)?,
                    image_type: row.get(3)?,
                },
            ))
        })?;

        let mut images_by_title: HashMap<String, Vec<TitleImages>> = HashMap::new();
        for row in rows {
            let (title_id, image) = row?;
            images_by_title.entry(title_id).or_default().push(image);
        }

        Ok(images_by_title)
    }

    pub fn get_title_genres(
        &self,
        title_ids: &[&String],
        limit: Option<u32>,
    ) -> Result<HashMap<String, Vec<Genre>>, DatabaseError> {
        if title_ids.is_empty() || limit == Some(0) {
            return Ok(HashMap::new());
        }

        let conn = self.pool.get()?;
        let placeholders = vec!["?"; title_ids.len()].join(", ");
        let query = format!(
            "SELECT title_id, id, name
             FROM (
                 SELECT
                     tg.title_id,
                     g.id,
                     g.name,
                     ROW_NUMBER() OVER (
                         PARTITION BY tg.title_id
                         ORDER BY tg.position, g.name
                     ) AS genre_rank
                 FROM title_genres AS tg
                 JOIN genres AS g ON g.id = tg.genre_id
                 WHERE tg.title_id IN ({})
             )
             WHERE (? IS NULL OR genre_rank <= ?)
             ORDER BY title_id, genre_rank",
            placeholders
        );

        let mut stmt = conn.prepare(&query)?;
        let params = rusqlite::params_from_iter(
            title_ids
                .iter()
                .map(|title_id| *title_id as &dyn rusqlite::ToSql)
                .chain(std::iter::repeat(&limit as &dyn rusqlite::ToSql).take(2)),
        );
        let rows = stmt.query_map(params, |row| {
            Ok((
                row.get::<_, String>(0)?,
                Genre {
                    id: row.get(1)?,
                    name: row.get(2)?,
                },
            ))
        })?;

        let mut genres_by_title: HashMap<String, Vec<Genre>> = HashMap::new();
        for row in rows {
            let (title_id, genre) = row?;
            genres_by_title.entry(title_id).or_default().push(genre);
        }

        Ok(genres_by_title)
    }
}

fn parse_image_type_param(image_type: &Option<ImageType>) -> Option<&str> {
    match image_type {
        Some(ImageType::Cover) => Some("cover"),
        Some(ImageType::Poster) => Some("poster"),
        None => None,
    }
}

#[derive(Debug)]
pub struct ImageFile {
    pub path: String,
    pub mime_type: String,
}

#[derive(Deserialize, Debug)]
pub struct MediaFile {
    id: String,
    pub path: String,
    pub file_size: u32,
}
