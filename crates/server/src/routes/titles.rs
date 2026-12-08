use axum::{
    Json,
    extract::{Path, State},
};

use crate::{db::Database, routes::Title};
use crate::{
    errors::{database::DatabaseError, response::AppError},
    routes::ImageType,
};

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

    println!("Title found: {:?}", result);
    let images = db
        .get_images(&title_id, Some(1), Some(ImageType::Cover))
        .map_err(|_| AppError::InternalError)?;

    let mut title_with_images = result;
    title_with_images.images = Some(images);

    Ok(Json(title_with_images))
}
// GET Specific title
