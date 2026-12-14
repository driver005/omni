//! Router-level tests for the upstream mount points.
//!
//! Only validation paths are exercised: they must answer without any upstream request, at both the
//! plain path and the `/kleinanzeigen` alias, while the existing `/api/*` routes keep working.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use serde_json::Value;
use tower::ServiceExt;

use kleinanzeigen::ai::{Analyst, PriceAnalyst};
use kleinanzeigen::config::Config;
use kleinanzeigen::db;
use kleinanzeigen::scrape::ScrapeClient;
use kleinanzeigen::state::AppState;

async fn state(dir: &tempfile::TempDir) -> AppState {
    let url = format!("sqlite://{}/upstream.db?mode=rwc", dir.path().display());
    let database = db::connect(&url).await.expect("database");
    let config = Config::from_env().expect("config");
    let scraper = Arc::new(ScrapeClient::new(&config).expect("scraper"));
    let analyst: Arc<dyn PriceAnalyst> = Arc::new(Analyst::from_config(config.ai()));
    AppState::new(database, config, scraper, analyst)
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body");
    serde_json::from_slice(&bytes).expect("json body")
}

#[tokio::test]
async fn validation_answers_at_both_paths() {
    let dir = tempfile::tempdir().expect("dir");
    let app = kleinanzeigen::api::router(state(&dir).await);
    for path in ["/search?foo=1", "/kleinanzeigen/search?foo=1"] {
        let response = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).expect("request"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
        let body = json_body(response).await;
        assert_eq!(
            body["error"], "Invalid parameters: foo: Unknown field.",
            "{path}"
        );
        assert_eq!(body["errors"]["foo"][0], "Unknown field.", "{path}");
    }
}

#[tokio::test]
async fn missing_required_params_are_field_errors() {
    let dir = tempfile::tempdir().expect("dir");
    let app = kleinanzeigen::api::router(state(&dir).await);
    for path in ["/listings/details", "/kleinanzeigen/listings/details"] {
        let response = app
            .clone()
            .oneshot(Request::get(path).body(Body::empty()).expect("request"))
            .await
            .expect("response");
        assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{path}");
        let body = json_body(response).await;
        assert_eq!(
            body["errors"]["listing"][0], "Missing data for required field.",
            "{path}"
        );
    }
}

#[tokio::test]
async fn health_and_existing_api_routes_still_answer() {
    let dir = tempfile::tempdir().expect("dir");
    let app = kleinanzeigen::api::router(state(&dir).await);
    let response = app
        .clone()
        .oneshot(
            Request::get("/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["endpoints"].as_array().expect("endpoints").len(), 19);

    let response = app
        .oneshot(
            Request::get("/api/health")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;
    assert_eq!(body["status"], "ok");
    assert_eq!(body["listings"], 0);
}
