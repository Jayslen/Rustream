use rusqlite::types::{FromSql, FromSqlResult};
use serde::{Deserialize, Serialize};

mod helpers;
pub mod images;
pub mod stream;
pub mod titles;

#[derive(Debug)]
enum RequestRange {
    Range(u64, u64, u64),
    Invalid,
}

#[derive(Deserialize, Serialize, Debug)]
pub enum ImageType {
    Cover,
    Poster,
}

impl FromSql for ImageType {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> FromSqlResult<Self> {
        let result = value.as_str()?;

        match result {
            "poster" => Ok(ImageType::Poster),
            "cover" => Ok(ImageType::Cover),
            _ => Err(rusqlite::types::FromSqlError::InvalidType),
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Title {
    pub id: String,
    pub title: String,
    pub media_type: String,
    pub plot: String,
    pub release_year: i32,
    pub images: Option<Vec<TitleImages>>,
    pub genres: Option<Vec<Genre>>,
    pub credits: Option<Vec<Credit>>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
// Remember there are some changes in the stash
pub struct ShortTitle {
    pub id: String,
    pub title: String,
    pub release_year: i32,
    pub media_type: String,
    pub images: Option<Vec<TitleImages>>,
    pub genres: Option<Vec<Genre>>,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Genre {
    pub id: String,
    pub name: String,
}

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Credit {
    pub person_id: String,
    pub name: String,
    pub credit_type: String,
    pub position: i32,
}

// type title_genres = Vec<String>;

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct TitleImages {
    pub id: String,
    pub path: String,
    pub image_type: String,
}
