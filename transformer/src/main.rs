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
use span_metrics::SpanMetrics;
use std::env;
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing_subscriber::filter::Targets;
use tracing_subscriber::prelude::*;
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;

#[derive(OpenApi)]
#[openapi(
    paths(translate, summarize, embed),
    components(schemas(Text, EmbedInput, EmbedKind, Vector, ErrorBody)),
    tags((name = "transform", description = "News text transformations with local Ollama models")),
)]
struct ApiDoc;

#[derive(Serialize, Deserialize, ToSchema)]
struct Text {
    text: String,
}

#[derive(Serialize, ToSchema)]
struct Vector {
    vector: Vec<f32>,
}

#[derive(Serialize, ToSchema)]
struct ErrorBody {
    error: String,
}

struct AppError(anyhow::Error);

// all errors come from the model, so report them as a bad gateway
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        tracing::error!("Error occurred: {}", self.0);
        let body = Json(ErrorBody { error: self.0.to_string() });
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
        var("OLLAMA_ENDPOINT", "http://localhost:11434"),
        var("OLLAMA_TRANSLATOR_MODEL", "translator"),
        var("OLLAMA_SUMMARIZER_MODEL", "summarizer"),
        var("OLLAMA_EMBEDDER_MODEL", "embeddinggemma"),
    )?);

    let app = Router::new()
        .route("/translate", post(translate))
        .route("/summarize", post(summarize))
        .route("/embed", post(embed))
        .route("/metrics", get(move || async move { metrics.render() }))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(TraceLayer::new_for_http())
        // after the trace layer, so readiness probes are not logged
        .route("/readyz", get(|| async { "ok" }))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}

/// Translate text
///
/// Translates the text to English.
#[utoipa::path(
    post,
    path = "/translate",
    tag = "transform",
    request_body = Text,
    responses(
        (status = 200, description = "Translated text", body = Text),
        (status = 502, description = "Model call failed", body = ErrorBody),
    ),
)]
async fn translate(State(ollama): State<Arc<Ollama>>, Json(input): Json<Text>) -> Result<Json<Text>, AppError> {
    let text = ollama.translate(&input.text).await?;
    Ok(Json(Text { text }))
}

/// Summarize text
///
/// Summarizes an article in any language (title on the first line, then a blank line, then the content). Returns a simpler English title on the first line, then a blank line, then the English summary.
#[utoipa::path(
    post,
    path = "/summarize",
    tag = "transform",
    request_body = Text,
    responses(
        (status = 200, description = "Summary", body = Text),
        (status = 502, description = "Model call failed", body = ErrorBody),
    ),
)]
async fn summarize(State(ollama): State<Arc<Ollama>>, Json(input): Json<Text>) -> Result<Json<Text>, AppError> {
    let text = ollama.summarize(&input.text).await?;
    Ok(Json(Text { text }))
}

#[derive(Deserialize, ToSchema)]
struct EmbedInput {
    text: String,
    kind: EmbedKind,
    /// Used only when `kind` is `document`. If empty or missing, `none` is used.
    title: Option<String>,
}

/// Embed text
///
/// Adds the embeddinggemma prompt prefix of the kind to the text, then embeds it:
/// `document`: `title: {title or none} | text: {text}`,
/// `query`: `task: search result | query: {text}`,
/// `similarity`: `task: sentence similarity | query: {text}`.
#[utoipa::path(
    post,
    path = "/embed",
    tag = "transform",
    request_body = EmbedInput,
    responses(
        (status = 200, description = "Embedding vector", body = Vector),
        (status = 502, description = "Model call failed", body = ErrorBody),
    ),
)]
async fn embed(State(ollama): State<Arc<Ollama>>, Json(input): Json<EmbedInput>) -> Result<Json<Vector>, AppError> {
    let vector = ollama.embed(input.kind, input.title.as_deref(), &input.text).await?;
    Ok(Json(Vector { vector }))
}
