mod ollama;

use anyhow::Result;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use ollama::Ollama;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::env;
use std::sync::Arc;
use tower_http::trace::TraceLayer;

struct AppState {
    ollama: Ollama,
    translator: String,
    summarizer: String,
    embedder: String,
}

#[derive(Serialize, Deserialize)]
struct Text {
    text: String,
}

#[derive(Serialize)]
struct Vector {
    vector: Vec<f32>,
}

struct AppError(anyhow::Error);

// all errors come from the model, so report them as a bad gateway
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        tracing::error!("Error occurred: {}", self.0);
        let body = Json(json!({ "error": self.0.to_string() }));
        (StatusCode::BAD_GATEWAY, body).into_response()
    }
}

impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv_flow::dotenv_flow().ok();

    tracing_subscriber::fmt::init();

    let var = |name: &str, default: &str| env::var(name).unwrap_or_else(|_| default.to_owned());
    let address = var("TRANSFORMER_ADDR", "127.0.0.1:3001");
    let state = Arc::new(AppState {
        ollama: Ollama::new(var("OLLAMA_ENDPOINT", "http://localhost:11433"))?,
        translator: var("OLLAMA_TRANSLATOR_MODEL", "translator"),
        summarizer: var("OLLAMA_SUMMARIZER_MODEL", "summarizer"),
        embedder: var("OLLAMA_EMBEDDER_MODEL", "embeddinggemma"),
    });

    let app = Router::new()
        .route("/translate", post(translate))
        .route("/summarize", post(summarize))
        .route("/embed", post(embed))
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}

// translate text to English
async fn translate(State(state): State<Arc<AppState>>, Json(input): Json<Text>) -> Result<Json<Text>, AppError> {
    let text = state.ollama.generate(&state.translator, &input.text).await?;
    Ok(Json(Text { text }))
}

// summarize English text
async fn summarize(State(state): State<Arc<AppState>>, Json(input): Json<Text>) -> Result<Json<Text>, AppError> {
    let text = state.ollama.generate(&state.summarizer, &input.text).await?;
    Ok(Json(Text { text }))
}

async fn embed(State(state): State<Arc<AppState>>, Json(input): Json<Text>) -> Result<Json<Vector>, AppError> {
    let vector = state.ollama.embed(&state.embedder, &input.text).await?;
    Ok(Json(Vector { vector }))
}
