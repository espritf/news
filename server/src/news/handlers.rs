use super::model::{News, NewsError, NewsInput, QueryParams, SourceInput};
use crate::app::AppState;
use crate::news::security::auth;
use anyhow::Result;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::middleware;
use axum::response::IntoResponse;
use axum::response::Response;
use axum::routing::{get, post};
use axum::Json;
use axum::Router;
use serde_json::json;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme};
use utoipa::{Modify, OpenApi};

pub fn routes(token: &str) -> Router<AppState> {
    Router::new()
        .route("/news", post(publish))
        .route("/news/:id/sources", post(add_source))
        .route_layer(middleware::from_fn_with_state(token.to_owned(), auth))
        .route("/news", get(list))
}

#[derive(OpenApi)]
#[openapi(
    paths(list, publish, add_source),
    components(schemas(News, NewsInput, SourceInput)),
    tags((name = "news", description = "News publishing and listing")),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;

struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi.components.as_mut().expect("components exist");
        components.add_security_scheme(
            "api_token",
            SecurityScheme::ApiKey(ApiKey::Header(ApiKeyValue::new("auth"))),
        );
    }
}

pub struct AppError(anyhow::Error);

// tell axum how to convert our error type into a Response
impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        if let Some(err) = self.0.downcast_ref::<NewsError>() {
            let body = Json(json!({ "error": err.to_string() }));
            return (StatusCode::UNPROCESSABLE_ENTITY, body).into_response();
        }

        tracing::error!("Error occurred: {}", self.0);
        (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error").into_response()
    }
}

// enable the use of ? to simplify error handling
impl<E> From<E> for AppError
where
    E: Into<anyhow::Error>,
{
    fn from(err: E) -> Self {
        Self(err.into())
    }
}

/// List news
///
/// Returns news items ordered by publish date, newest first.
#[utoipa::path(
    get,
    path = "/news",
    tag = "news",
    params(QueryParams),
    responses(
        (status = 200, description = "News items", body = [News]),
        (status = 500, description = "Internal server error"),
    ),
)]
pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<QueryParams>,
) -> Result<Json<Vec<News>>, AppError> {
    tracing::info!("Listing news");

    tracing::debug!("Query params: {:?}", params);

    let news = state.repo.list(params.limit.unwrap_or(100)).await?;
    Ok(Json(news))
}

/// Publish news
///
/// Stores the news item. Requires the `auth` header to match the configured API token.
#[utoipa::path(
    post,
    path = "/news",
    tag = "news",
    request_body = NewsInput,
    responses(
        (status = 200, description = "Created news item", body = News),
        (status = 401, description = "Missing or invalid auth header"),
        (status = 422, description = "Empty content"),
        (status = 500, description = "Internal server error"),
    ),
    security(("api_token" = [])),
)]
pub async fn publish(
    State(state): State<AppState>,
    Json(input): Json<NewsInput>,
) -> Result<Json<News>, AppError> {
    tracing::info!("Publishing news");

    let news = state.publisher().publish(input).await?;

    Ok(Json(news))
}

/// Add a source to news
///
/// Adds the source to the sources of the news item, if it is not there yet.
/// Requires the `auth` header to match the configured API token.
#[utoipa::path(
    post,
    path = "/news/{id}/sources",
    tag = "news",
    params(("id" = i32, Path, description = "News id")),
    request_body = SourceInput,
    responses(
        (status = 200, description = "Updated news item", body = News),
        (status = 401, description = "Missing or invalid auth header"),
        (status = 404, description = "News not found"),
        (status = 500, description = "Internal server error"),
    ),
    security(("api_token" = [])),
)]
pub async fn add_source(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(input): Json<SourceInput>,
) -> Result<Response, AppError> {
    tracing::info!("Adding source to news {}", id);

    match state.repo.add_source(id, input.source).await? {
        Some(news) => Ok(Json(news).into_response()),
        None => Ok(StatusCode::NOT_FOUND.into_response()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::MockNewsRepository;
    use axum::body::Body;
    use axum::http::{header, Method, Request};
    use chrono::NaiveDateTime;
    use serde_json::json;
    use std::str::FromStr;
    use std::sync::Arc;
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_create_unauth() {
        let mut repo = MockNewsRepository::new();
        repo.expect_create().never();

        let repo = Arc::new(repo);
        let state = AppState { repo };
        let token = "test".to_string();

        let app = routes(&token).with_state(state);
        let request = Request::builder()
            .method(Method::POST)
            .uri("/news")
            .body(Body::empty())
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_create_auth() {
        let mut repo = MockNewsRepository::new();
        repo.expect_create().return_once(|_| {
            Ok(News::new(
                1,
                "title".to_string(),
                NaiveDateTime::from_str("2024-01-01T18:00:00").unwrap(),
                Vec::new(),
                "content".to_string(),
            ))
        });

        let repo = Arc::new(repo);
        let state = AppState { repo };
        let token = "test".to_string();

        let app = routes(&token).with_state(state);
        let request: Request<String> = Request::builder()
            .method(Method::POST)
            .uri("/news")
            .header("auth", token)
            .header(header::CONTENT_TYPE, mime::APPLICATION_JSON.as_ref())
            .body(
                json!({
                    "title": "title",
                    "pub_date": "2024-01-01T18:00:00",
                    "sources": ["test"],
                    "content": "content"
                })
                .to_string()
                .into(),
            )
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_create_empty_content() {
        let mut repo = MockNewsRepository::new();
        repo.expect_create().never();

        let repo = Arc::new(repo);
        let state = AppState { repo };
        let token = "test".to_string();

        let app = routes(&token).with_state(state);
        let request: Request<String> = Request::builder()
            .method(Method::POST)
            .uri("/news")
            .header("auth", token)
            .header(header::CONTENT_TYPE, mime::APPLICATION_JSON.as_ref())
            .body(
                json!({
                    "title": "title",
                    "pub_date": "2024-01-01T18:00:00",
                    "sources": ["test"],
                    "content": "  "
                })
                .to_string()
                .into(),
            )
            .unwrap();

        let response = app.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    fn add_source_request(token: Option<&str>) -> Request<String> {
        let mut builder = Request::builder()
            .method(Method::POST)
            .uri("/news/1/sources")
            .header(header::CONTENT_TYPE, mime::APPLICATION_JSON.as_ref());
        if let Some(token) = token {
            builder = builder.header("auth", token);
        }
        builder
            .body(json!({ "source": "https://example.com/a" }).to_string())
            .unwrap()
    }

    #[tokio::test]
    async fn test_add_source_unauth() {
        let mut repo = MockNewsRepository::new();
        repo.expect_add_source().never();

        let state = AppState { repo: Arc::new(repo) };
        let app = routes("test").with_state(state);

        let response = app.oneshot(add_source_request(None)).await.unwrap();

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_add_source() {
        let mut repo = MockNewsRepository::new();
        repo.expect_add_source()
            .withf(|id, source| *id == 1 && source == "https://example.com/a")
            .return_once(|_, source| {
                Ok(Some(News::new(
                    1,
                    "title".to_string(),
                    NaiveDateTime::from_str("2024-01-01T18:00:00").unwrap(),
                    vec![source],
                    "content".to_string(),
                )))
            });

        let state = AppState { repo: Arc::new(repo) };
        let app = routes("test").with_state(state);

        let response = app.oneshot(add_source_request(Some("test"))).await.unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_add_source_not_found() {
        let mut repo = MockNewsRepository::new();
        repo.expect_add_source().return_once(|_, _| Ok(None));

        let state = AppState { repo: Arc::new(repo) };
        let app = routes("test").with_state(state);

        let response = app.oneshot(add_source_request(Some("test"))).await.unwrap();

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
    }
}
