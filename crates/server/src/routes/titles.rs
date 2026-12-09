use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;

use crate::errors::response::AppError;
use crate::{db::Database, routes::Title};

#[derive(Deserialize)]
pub struct TitlesQuery {
    limit: Option<u32>,
    offset: Option<u32>,
}

#[axum_macros::debug_handler]
pub async fn get_titles(
    State(db): State<Database>,
    Query(query): Query<TitlesQuery>,
) -> Result<Json<Vec<Title>>, AppError> {
    let limit = query.limit.unwrap_or(10);
    let offset = query.offset.unwrap_or(0);
    let mut titles = db.get_titles(limit, offset)?;

    // Images must always return a vector of images, even if empty.
    // Execution could not fail if images are not found, or db failed.
    let images = db.get_title_posters(&titles.iter().map(|f| &f.id).collect::<Vec<&String>>())?;

    for title in &mut titles {
        let image = images.get(&title.id);
        if let Some(image) = image {
            title.images = Some(vec![image.clone()]);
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

    let images = db.get_images(&title_id, None, None)?;

    let genres = db.get_genres(&title_id)?;
    let credits = db.get_credits(&title_id)?;

    let mut title_with_images = result;
    title_with_images.images = Some(images);
    title_with_images.genres = Some(genres);
    title_with_images.credits = Some(credits);

    Ok(Json(title_with_images))
}
