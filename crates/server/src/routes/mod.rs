use serde::{Deserialize, Serialize};

mod helpers;
pub mod stream;
pub mod titles;

#[derive(Debug)]
enum RequestRange {
    Range(u64, u64, u64),
    Invalid,
}

#[derive(Deserialize, Serialize, Debug)]
pub struct Title {
    pub id: String,
    pub titlte: String,
    pub media_type: String,
    pub plot: String,
    pub release_year: i32,
    pub images: Option<Vec<TitleImages>>,
}

// type title_genres = Vec<String>;

#[derive(Deserialize, Serialize, Debug)]
pub struct TitleImages {
    pub id: String,
    pub path: String,
    pub image_type: String,
}
