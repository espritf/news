mod ollama;
mod span_metrics;

use anyhow::Result;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use metrics_exporter_prometheus::PrometheusBuilder;
use ollama::{EmbedKind, Ollama};
use serde::{Deserialize, Serialize};
use serde_json::json;
use span_metrics::SpanMetrics;
use std::env;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;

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

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        // only spans from this crate, so tower-http request spans are skipped
        .with(SpanMetrics.with_filter(Targets::new().with_target("transformer", tracing::Level::TRACE)))
        .init();

    // model calls take seconds, so the default buckets are too small
    let metrics = PrometheusBuilder::new()
        .set_buckets(&[0.1, 0.5, 1.0, 2.5, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0, 600.0])?
        .install_recorder()?;

    let var = |name: &str, default: &str| env::var(name).unwrap_or_else(|_| default.to_owned());
    let address = var("TRANSFORMER_ADDR", "127.0.0.1:3001");
    let state = Arc::new(Ollama::new(
        var("OLLAMA_ENDPOINT", "http://localhost:11433"),
        var("OLLAMA_TRANSLATOR_MODEL", "translator"),
        var("OLLAMA_SUMMARIZER_MODEL", "summarizer"),
        var("OLLAMA_EMBEDDER_MODEL", "embeddinggemma"),
    )?);

    let app = Router::new()
        .route("/translate", post(translate))
        .route("/summarize", post(summarize))
        .route("/embed", post(embed))
        .route("/metrics", get(move || async move { metrics.render() }))
        .layer(TraceLayer::new_for_http())
        // after the trace layer, so readiness probes are not logged
        .route("/readyz", get(|| async { "ok" }))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}

// translate text to English
async fn translate(State(ollama): State<Arc<Ollama>>, Json(input): Json<Text>) -> Result<Json<Text>, AppError> {
    let text = ollama.translate(&input.text).await?;
    Ok(Json(Text { text }))
}

// summarize English text
async fn summarize(State(ollama): State<Arc<Ollama>>, Json(input): Json<Text>) -> Result<Json<Text>, AppError> {
    let text = ollama.summarize(&input.text).await?;
    Ok(Json(Text { text }))
}

#[derive(Deserialize)]
struct EmbedInput {
    text: String,
    kind: EmbedKind,
    title: Option<String>,
}

// embed text with the prompt prefix of its kind
async fn embed(State(ollama): State<Arc<Ollama>>, Json(input): Json<EmbedInput>) -> Result<Json<Vector>, AppError> {
    let vector = ollama.embed(input.kind, input.title.as_deref(), &input.text).await?;
    Ok(Json(Vector { vector }))
}
