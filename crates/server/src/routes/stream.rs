use axum::{
    body::Body,
    extract::{Path, State},
    http::{HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
};
use tokio::{
    fs::File,
    io::{AsyncReadExt, AsyncSeekExt, SeekFrom},
};
use tokio_util::io::ReaderStream;

use crate::{
    db::Database,
    routes::{RequestRange, helpers::parse_range},
};

pub async fn watch_route(
    State(db): State<Database>,
    Path(title_id): Path<String>,
    req_header: HeaderMap,
) -> impl IntoResponse {
    let media_file = db.get_media(&title_id).unwrap();

    let file_path: &str = &media_file.path;
    let file_size = media_file.file_size as u64;

    let mut f = File::open(file_path).await.unwrap();

    let mut res_header = HeaderMap::new();
    res_header.insert("Content-Type", HeaderValue::from_static("video/mp4"));
    res_header.insert("Accept-Ranges", HeaderValue::from_static("bytes"));

    let req_range = parse_range(req_header.get("Range"), file_size);

    match req_range {
        RequestRange::Range(from, to, length) => {
            let _ = &mut f.seek(SeekFrom::Start(from)).await;
            let limit_reader = f.take(length);
            let stream = ReaderStream::new(limit_reader);

            res_header.insert(
                "Content-Range",
                HeaderValue::from_str(&format!("bytes {}-{}/{}", from, to, file_size)).unwrap(),
            );

            res_header.insert(
                "Content-Length",
                HeaderValue::from_str(&format!("{}", length)).unwrap(),
            );

            return (
                StatusCode::PARTIAL_CONTENT,
                res_header,
                Body::from_stream(stream),
            );
        }
        RequestRange::Invalid => {
            return (StatusCode::RANGE_NOT_SATISFIABLE, res_header, Body::empty());
        }
    }
}

pub async fn metadata_title_route(
    State(db): State<Database>,
    Path(title_id): Path<String>,
    req_header: HeaderMap,
) -> impl IntoResponse {
    let media_file = db.get_media(&title_id).unwrap();
    let file_size = media_file.file_size as u64;

    let mut res_header = HeaderMap::new();

    res_header.insert("Content-Type", HeaderValue::from_static("video/mp4"));
    res_header.insert("Accept-Ranges", HeaderValue::from_static("bytes"));

    let req_range = parse_range(req_header.get("Range"), file_size);

    match req_range {
        RequestRange::Range(from, to, length) => {
            res_header.insert(
                "Content-Range",
                HeaderValue::from_str(&format!("bytes {}-{}/{}", from, to, file_size)).unwrap(),
            );

            res_header.insert(
                "Content-Length",
                HeaderValue::from_str(&format!("{}", length)).unwrap(),
            );

            return (StatusCode::PARTIAL_CONTENT, res_header, Body::empty());
        }
        RequestRange::Invalid => {
            return (StatusCode::RANGE_NOT_SATISFIABLE, res_header, Body::empty());
        }
    }
}
