use std::sync::Arc;

use bytes::Bytes;
use errors::AppError;
use http::{HeaderMap, StatusCode};
use tower::ServiceExt;

use crate::{
    AxumBackend, Handler, HealthHandler, Method, RequestContext, RouteTable, RouteTableBuilder,
    Router,
};

/// Test handler echoing `{id}` and the authenticated principal.
struct ParamHandler;

#[async_trait::async_trait]
impl Handler for ParamHandler {
    async fn handle(
        &self,
        request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError> {
        let context = request
            .extensions()
            .get::<RequestContext>()
            .ok_or_else(|| AppError::internal("missing request context"))?;
        let id = context
            .param("id")
            .ok_or_else(|| AppError::internal("missing path parameter"))?;
        let principal = context.principal().unwrap_or("anonymous");
        let body = format!("{id}:{principal}");
        let mut response = http::Response::new(Bytes::from(body));
        response.headers_mut().insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("text/plain"),
        );
        Ok(response)
    }
}

fn table() -> RouteTable {
    RouteTableBuilder::new()
        .add(Method::Get, "/health", Arc::new(HealthHandler::new()))
        .add(Method::Get, "/v1/tasks/{id}", Arc::new(ParamHandler))
        .build()
}

fn request(method: Method, path: &str) -> axum::extract::Request {
    http::Request::builder()
        .method(method.as_http())
        .uri(path)
        .body(axum::body::Body::empty())
        .expect("request builds")
}

async fn respond(
    router: &Router,
    request: axum::extract::Request,
) -> (StatusCode, HeaderMap, Bytes) {
    let response = AxumBackend::to_axum(router)
        .oneshot(request)
        .await
        .expect("application responds");
    let (parts, body) = response.into_parts();
    let body = axum::body::to_bytes(body, usize::MAX)
        .await
        .expect("body collects");
    (parts.status, parts.headers, body)
}

#[tokio::test]
async fn param_extraction_collects_path_params_and_principal() {
    let router = table().freeze();
    let mut request = request(Method::Get, "/v1/tasks/task-42");
    request
        .headers_mut()
        .insert("x-principal-id", "user-7".parse().expect("header value"));
    let (status, _, body) = respond(&router, request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, Bytes::from_static(b"task-42:user-7"));
}

#[tokio::test]
async fn unknown_path_returns_404_json_envelope() {
    let router = table().freeze();
    let (status, _, body) = respond(&router, request(Method::Get, "/missing")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let body: serde_json::Value = serde_json::from_slice(&body).expect("404 body is JSON");
    assert_eq!(body["error"]["code"], "NOT_FOUND");
}

#[tokio::test]
async fn method_mismatch_returns_405_with_allow_header() {
    let router = table().freeze();
    let (status, headers, body) =
        respond(&router, request(Method::Post, "/v1/tasks/task-42")).await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(
        headers
            .get(http::header::ALLOW)
            .and_then(|value| value.to_str().ok()),
        Some("GET")
    );
    let body: serde_json::Value = serde_json::from_slice(&body).expect("405 body is JSON");
    assert_eq!(body["error"]["code"], "METHOD_NOT_ALLOWED");
}

#[tokio::test]
async fn health_handler_returns_ok_json() {
    let router = table().freeze();
    let (status, headers, body) = respond(&router, request(Method::Get, "/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        headers
            .get(http::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );
    let body: serde_json::Value = serde_json::from_slice(&body).expect("health body is JSON");
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn route_listing_reports_method_and_template() {
    let router = table().freeze();
    let routes = router.routes();
    assert_eq!(routes.len(), 2);
    assert_eq!(routes[0].method(), Method::Get);
    assert_eq!(routes[0].path(), "/health");
    assert_eq!(routes[1].path(), "/v1/tasks/{id}");
}

#[tokio::test]
async fn merge_combines_route_tables() {
    let left = RouteTableBuilder::new()
        .add(Method::Get, "/health", Arc::new(HealthHandler::new()))
        .build();
    let right = RouteTableBuilder::new()
        .add(Method::Get, "/v1/tasks/{id}", Arc::new(ParamHandler))
        .build();
    let router = left.merge(right).freeze();
    assert_eq!(router.routes().len(), 2);
}

#[tokio::test]
async fn static_segment_wins_over_parameter_segment() {
    let router = RouteTableBuilder::new()
        .add(Method::Get, "/v1/tasks/me", Arc::new(HealthHandler::new()))
        .add(Method::Get, "/v1/tasks/{id}", Arc::new(ParamHandler))
        .freeze();
    let (status, _, body) = respond(&router, request(Method::Get, "/v1/tasks/me")).await;
    assert_eq!(status, StatusCode::OK);
    let body: serde_json::Value = serde_json::from_slice(&body).expect("static route body is JSON");
    assert_eq!(body["status"], "ok");
}
