use crate::news::handlers::AppError;
use crate::news::security::auth;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Path, Request, State};
use axum::http::StatusCode;
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, put};
use axum::{Json, Router};
use chrono::NaiveDate;
use std::path::PathBuf;
use tower::ServiceExt;
use tower_http::services::ServeFile;

// narrated news of one day is stored as `<dir>/<date>.mp3`
const MAX_SIZE: usize = 100 * 1024 * 1024;

pub fn routes(token: &str, dir: PathBuf) -> Router {
    Router::new()
        .route("/audio/:date", put(upload))
        .route_layer(middleware::from_fn_with_state(token.to_owned(), auth))
        .layer(DefaultBodyLimit::max(MAX_SIZE))
        .route("/audio", get(list))
        .route("/audio/:date", get(download))
        .with_state(dir)
}

fn file(dir: &std::path::Path, date: NaiveDate) -> PathBuf {
    dir.join(format!("{date}.mp3"))
}

// dates that have audio, newest first
async fn list(State(dir): State<PathBuf>) -> Result<Json<Vec<NaiveDate>>, AppError> {
    let mut dates: Vec<NaiveDate> = Vec::new();
    let mut entries = tokio::fs::read_dir(&dir).await?;
    while let Some(entry) = entries.next_entry().await? {
        let name = entry.file_name();
        if let Some(date) = name.to_str().and_then(|n| n.strip_suffix(".mp3")).and_then(|d| d.parse().ok()) {
            dates.push(date);
        }
    }
    dates.sort_unstable_by(|a, b| b.cmp(a));
    Ok(Json(dates))
}

// ServeFile supports range requests, so the player can seek
async fn download(State(dir): State<PathBuf>, Path(date): Path<NaiveDate>, request: Request) -> Response {
    ServeFile::new(file(&dir, date)).oneshot(request).await.into_response()
}

async fn upload(
    State(dir): State<PathBuf>,
    Path(date): Path<NaiveDate>,
    body: Bytes,
) -> Result<StatusCode, AppError> {
    tracing::info!("Uploading audio for {}", date);
    tokio::fs::write(file(&dir, date), body).await?;
    Ok(StatusCode::NO_CONTENT)
}
