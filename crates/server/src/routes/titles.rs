use std::collections::HashMap;

use axum::{
    Json,
    extract::Path,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use tokio::time::error::Error;

use crate::{db::Database, routes::Title};
use rusqlite::Error::QueryReturnedNoRows;

#[derive(Serialize)]
struct ErrorResponse {
    message: String,
    status: u16,
}

pub enum AppError {
    TitleNotFound,
    InternalError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::TitleNotFound => (StatusCode::NOT_FOUND, "Title not found".to_string()),
            AppError::InternalError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error: ".to_string(),
            ),
        };

        (status, message).into_response()
    }
}

#[axum_macros::debug_handler]
pub async fn get_title(Path(title_id): Path<String>) -> Result<Json<Title>, AppError> {
    let db = Database::new();
    let result = db.get_title(&title_id).map_err(|err| {
        if let rusqlite::Error::QueryReturnedNoRows = err {
            AppError::TitleNotFound
        } else {
            AppError::InternalError
        }
    })?;

    let images = db
        .get_images(&title_id)
        .map_err(|_| AppError::InternalError)?;

    let mut title_with_images = result;
    title_with_images.images = Some(images);

    Ok(Json(title_with_images))
}
// GET Specific title
