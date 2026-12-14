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

/// The answered request: status, parsed body and the raw text (key order).
async fn reply(app: axum::Router, path: &str) -> (StatusCode, Value, String) {
    let response = app
        .oneshot(Request::get(path).body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .expect("body");
    let text = String::from_utf8(bytes.to_vec()).expect("utf8 body");
    let body = serde_json::from_str(&text).expect("json body");
    (status, body, text)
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
async fn two_unknown_params_are_reported_together() {
    let dir = tempfile::tempdir().expect("dir");
    let app = kleinanzeigen::api::router(state(&dir).await);
    let (status, body, text) = reply(app, "/search?zzz=1&aaa=2").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body["error"],
        "Invalid parameters: zzz: Unknown field.; aaa: Unknown field."
    );
    assert_eq!(body["errors"]["zzz"], serde_json::json!(["Unknown field."]));
    assert_eq!(body["errors"]["aaa"], serde_json::json!(["Unknown field."]));
    assert!(
        text.contains(r#""errors":{"zzz":["Unknown field."],"aaa":["Unknown field."]}"#),
        "{text}"
    );
}

#[tokio::test]
async fn unknown_param_and_range_failure_are_reported_together() {
    let dir = tempfile::tempdir().expect("dir");
    let app = kleinanzeigen::api::router(state(&dir).await);
    let (status, body, _) = reply(app, "/search?foo=1&page_size=101").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body["error"],
        "Invalid parameters: foo: Unknown field.; page_size: Must be greater than or \
         equal to 1 and less than or equal to 100."
    );
    assert_eq!(body["errors"]["foo"], serde_json::json!(["Unknown field."]));
    assert_eq!(
        body["errors"]["page_size"],
        serde_json::json!(["Must be greater than or equal to 1 and less than or equal to 100."])
    );
}

#[tokio::test]
async fn choice_and_ref_failures_are_reported_together() {
    let dir = tempfile::tempdir().expect("dir");
    let app = kleinanzeigen::api::router(state(&dir).await);
    let (status, body, _) = reply(
        app,
        "/search?sort=sideways&query=https%3A%2F%2Fwww.kleinanzeigen.de%2F",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body["error"],
        "Invalid parameters: \
         query: Not a search link (expected …/s-<…>/k0… or …/s-suchanfrage.html?keywords=…).; \
         sort: Must be one of: newest, price_asc, price_desc, distance."
    );
    assert_eq!(
        body["errors"]["query"],
        serde_json::json!([
            "Not a search link (expected …/s-<…>/k0… or …/s-suchanfrage.html?keywords=…)."
        ])
    );
    assert_eq!(
        body["errors"]["sort"],
        serde_json::json!(["Must be one of: newest, price_asc, price_desc, distance."])
    );
}

#[tokio::test]
async fn window_and_unknown_param_are_reported_together() {
    let dir = tempfile::tempdir().expect("dir");
    let app = kleinanzeigen::api::router(state(&dir).await);
    let (status, body, _) = reply(app, "/search?zzz=1&page=101&page_size=100").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(
        body["error"],
        "Invalid parameters: zzz: Unknown field.; page: Kleinanzeigen serves the first 10000 \
         results of a search: page x page_size must stay at or below 10000."
    );
    assert_eq!(body["errors"]["zzz"], serde_json::json!(["Unknown field."]));
    assert_eq!(
        body["errors"]["page"],
        serde_json::json!([concat!(
            "Kleinanzeigen serves the first 10000 results of a search: ",
            "page x page_size must stay at or below 10000."
        )])
    );
    assert!(body["errors"].get("page_size").is_none(), "{body}");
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
