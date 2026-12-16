use axum::{Router, routing};

mod db;
mod errors;
mod routes;

use routes::{images, stream};

use crate::routes::titles;

#[tokio::main]
async fn main() {
    let db = db::Database::new().expect("Erro while initilizing db");
    let app = Router::new()
        .route("/images/{image_id}", routing::get(images::get_image))
        .route("/watch/{title_id}", routing::get(stream::watch_route))
        .route("/titles", routing::get(titles::get_titles))
        .route("/titles/{title_id}", routing::get(titles::get_title))
        .route("/titles/random", routing::get(titles::get_random_title))
        .route(
            "/metadata/{title_id}",
            routing::head(stream::metadata_title_route),
        )
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
