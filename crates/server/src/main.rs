use axum::{Router, routing};

mod db;
mod routes;

use routes::stream;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/watch/{title_id}", routing::get(stream::watch_route))
        .route(
            "/metadata/{title_id}",
            routing::head(stream::metadata_title_route),
        );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3001").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
