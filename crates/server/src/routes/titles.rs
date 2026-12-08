use axum::{
    Json,
    extract::{Path, Query, State},
};
use serde::Deserialize;

use crate::errors::{database::DatabaseError, response::AppError};
use crate::{
    db::Database,
    routes::{ImageType, Title},
};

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
    let mut titles = db.get_titles(limit, offset).map_err(|err| {
        println!("Error fetching titles: {:?}", err);
        AppError::InternalError
    })?;

    for title in &mut titles {
        let images = db
            .get_images(&title.id, Some(1), Some(ImageType::Poster))
            .map_err(|err| {
                println!("Error fetching poster for title {}: {:?}", title.id, err);
                AppError::InternalError
            })?;
        title.images = Some(images);
    }

    Ok(Json(titles))
}

#[axum_macros::debug_handler]
pub async fn get_title(
    State(db): State<Database>,
    Path(title_id): Path<String>,
) -> Result<Json<Title>, AppError> {
    let result = db.get_title(&title_id).map_err(|err| {
        if let DatabaseError::NotFound = err {
            println!("Title not found: {}", title_id);
            AppError::TitleNotFound
        } else {
            println!("Database error: {:?}", err);
            AppError::InternalError
        }
    })?;

    let images = db.get_images(&title_id, None, None).map_err(|err| {
        println!("Error fetching images {:?}", err);
        AppError::InternalError
    })?;

    let genres = db.get_genres(&title_id).map_err(|err| {
        println!("Error fetching genres for title {}: {:?}", title_id, err);
        AppError::InternalError
    })?;
    let credits = db.get_credits(&title_id).map_err(|err| {
        println!("Error fetching credits for title {}: {:?}", title_id, err);
        AppError::InternalError
    })?;

    let mut title_with_images = result;
    title_with_images.images = Some(images);
    title_with_images.genres = Some(genres);
    title_with_images.credits = Some(credits);

    Ok(Json(title_with_images))
}
