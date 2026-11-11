use anyhow::Result;
use axum::routing::get;
use news::app::AppState;
use news::audio;
use news::news::handlers::{routes, ApiDoc};
use news::news::repository::NewsRepositoryImpl;
use news::pool::Pool;
use std::env;
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[tokio::main]
async fn main() -> Result<()> {
    dotenv_flow::dotenv_flow().ok();

    tracing_subscriber::fmt::init();

    let uri = &env::var("DATABASE_URL")?;
    let address = &env::var("SERVER_ADDR")?;

    let pool = Pool::new(uri)?;
    let repo = Arc::new(NewsRepositoryImpl::new(pool));

    let state = AppState { repo };

    let cors = CorsLayer::new().allow_origin(Any);

    let token = env::var("NEWS_API_TOKEN")?;

    let audio_dir = env::var("AUDIO_DIR")?;
    std::fs::create_dir_all(&audio_dir)?;

    let app = routes(&token)
        .with_state(state)
        .merge(audio::routes(&token, audio_dir.into()))
        .layer(TraceLayer::new_for_http())
        // after the trace layer, so readiness probes are not logged
        .route("/readyz", get(|| async { "ok" }))
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .layer(cors);

    let listener = tokio::net::TcpListener::bind(address).await?;
    tracing::info!("listening on {}", listener.local_addr()?);

    axum::serve(listener, app).await?;

    Ok(())
}
