use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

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
