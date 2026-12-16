use axum::{
    Json,
    extract::{Path, Query, State},
};
use library::structs::MediaType;
use serde::Deserialize;

use crate::{
    db::Database,
    routes::{ImageType, Title},
};
use crate::{errors::response::AppError, routes::ShortTitle};

#[derive(Deserialize)]
pub struct TitlesQuery {
    limit: Option<u32>,
    offset: Option<u32>,
    media_type: Option<String>,
}

#[axum_macros::debug_handler]
pub async fn get_titles(
    State(db): State<Database>,
    Query(query): Query<TitlesQuery>,
) -> Result<Json<Vec<ShortTitle>>, AppError> {
    let limit = query.limit.unwrap_or(10);
    let offset = query.offset.unwrap_or(0);

    // Refactor in future
    let media_type = MediaType::from_str(&query.media_type.unwrap_or("".to_string()));

    let mut titles = db.get_titles(limit, offset, media_type)?;

    // Images must always return a vector of images, even if empty.
    // Execution could not fail if images are not found, or db failed.
    let title_ids = &titles
        .iter()
        .map(|title| &title.id)
        .collect::<Vec<&String>>();

    let images = db.get_title_images(title_ids, Some(ImageType::Poster), Some(1), false)?;
    let genres = db.get_title_genres(title_ids, Some(1))?;

    for title in &mut titles {
        title.images = Some(images.get(&title.id).cloned().unwrap_or_default());

        let genre = genres.get(&title.id);
        if let Some(genre) = genre {
            title.genres = Some(genre.clone());
        }
    }
    Ok(Json(titles))
}

#[axum_macros::debug_handler]
pub async fn get_title(
    State(db): State<Database>,
    Path(title_id): Path<String>,
) -> Result<Json<Title>, AppError> {
    let result = db.get_title(&title_id)?;

    let poster = db
        .get_title_images(&[&title_id], Some(ImageType::Poster), Some(1), true)?
        .get(&title_id)
        .cloned()
        .unwrap_or_default();

    let cover = db
        .get_title_images(&[&title_id], Some(ImageType::Cover), Some(1), true)?
        .get(&title_id)
        .cloned()
        .unwrap_or_default();

    let genres = db
        .get_title_genres(&[&title_id], None)?
        .get(&title_id)
        .cloned()
        .unwrap_or_default();
    let credits = db.get_credits(&title_id)?;

    let mut title_with_images = result;
    title_with_images.images = Some(vec![poster, cover].concat());
    title_with_images.genres = Some(genres);
    title_with_images.credits = Some(credits);

    Ok(Json(title_with_images))
}

#[axum_macros::debug_handler]
pub async fn get_random_title(State(db): State<Database>) -> Result<Json<Title>, AppError> {
    let result = db.get_random_title()?;

    let images = db
        .get_title_images(&[&result.id], Some(ImageType::Cover), Some(1), true)?
        .get(&result.id)
        .cloned()
        .unwrap_or_default();

    let genres = db
        .get_title_genres(&[&result.id], Some(1))?
        .get(&result.id)
        .cloned()
        .unwrap_or_default();

    let mut title_with_images = result;
    title_with_images.images = Some(images);
    title_with_images.genres = Some(genres);

    Ok(Json(title_with_images))
}
