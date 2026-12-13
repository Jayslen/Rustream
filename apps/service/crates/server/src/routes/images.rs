use axum::{
    body::Body,
    extract::{Path, State},
    http::{HeaderValue, Response, header},
};

use crate::{
    db::Database,
    errors::{database::DatabaseError, response::AppError},
};

pub async fn get_image(
    State(db): State<Database>,
    Path(image_id): Path<String>,
) -> Result<Response<Body>, AppError> {
    let image = db.get_image(&image_id).map_err(|error| match error {
        DatabaseError::NotFound => AppError::ImageNotFound,
        other => {
            eprintln!("Error looking up image {image_id}: {other:?}");
            AppError::InternalError
        }
    })?;

    let bytes = tokio::fs::read(&image.path).await.map_err(|error| {
        eprintln!(
            "Error reading image {} from {}: {error}",
            image_id, image.path
        );
        AppError::InternalError
    })?;

    let content_type = HeaderValue::from_str(&image.mime_type).map_err(|error| {
        eprintln!("Invalid MIME type for image {image_id}: {error}");
        AppError::InternalError
    })?;

    Response::builder()
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "public, max-age=86400")
        .body(Body::from(bytes))
        .map_err(|error| {
            eprintln!("Error constructing image response for {image_id}: {error}");
            AppError::InternalError
        })
}
