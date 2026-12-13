use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::errors::database::DatabaseError;

pub enum AppError {
    TitleNotFound,
    ImageNotFound,
    InternalError,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::TitleNotFound => (StatusCode::NOT_FOUND, "Title not found".to_string()),
            AppError::ImageNotFound => (StatusCode::NOT_FOUND, "Image not found".to_string()),
            AppError::InternalError => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error: ".to_string(),
            ),
        };

        (status, message).into_response()
    }
}

impl From<DatabaseError> for AppError {
    fn from(value: DatabaseError) -> Self {
        println!("Database error: {:#?}", value);
        match value {
            DatabaseError::NotFound => AppError::TitleNotFound,
            _ => AppError::InternalError,
        }
    }
}
