use std::sync::Arc;

use bytes::Bytes;
use errors::AppError;
use routing::{Handler, HealthHandler, Method, RouteTableBuilder, Router, RouterBackend};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use crate::HttpServer;

/// Test handler returning a small JSON payload.
struct EchoHandler;

#[async_trait::async_trait]
impl Handler for EchoHandler {
    async fn handle(
        &self,
        request: http::Request<Bytes>,
    ) -> Result<http::Response<Bytes>, AppError> {
        let body = format!("read:{}", request.body().len());
        Ok(http::Response::new(Bytes::from(body)))
    }
}

fn router() -> Router {
    RouteTableBuilder::new()
        .add(Method::Get, "/health", Arc::new(HealthHandler::new()))
        .add(Method::Post, "/echo", Arc::new(EchoHandler))
        .freeze()
}

async fn send_raw(address: std::net::SocketAddr, request: &str) -> String {
    let mut stream = TcpStream::connect(address).await.expect("connect");
    stream
        .write_all(request.as_bytes())
        .await
        .expect("write request");
    let mut response = Vec::new();
    stream
        .read_to_end(&mut response)
        .await
        .expect("read response");
    String::from_utf8_lossy(&response).into_owned()
}

#[tokio::test]
async fn plain_http_boots_and_serves_health() {
    let handle = HttpServer::builder()
        .bind("127.0.0.1:0".parse().expect("address"))
        .start(router())
        .await
        .expect("server starts");
    let address = handle.local_addr();
    assert_eq!(address.ip().to_string(), "127.0.0.1");
    assert_ne!(address.port(), 0);

    let request = format!("GET /health HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    let response = send_raw(address, &request).await;

    assert!(
        response.starts_with("HTTP/1.1 200"),
        "response was {response}"
    );
    assert!(
        response.contains(r#"{"status":"ok"}"#),
        "response was {response}"
    );
    handle.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn health_is_served_by_the_hyper_service_backend() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("listener binds");
    let address = listener.local_addr().expect("bound address");
    let task = tokio::spawn(async move {
        let _ = routing::HyperServiceBackend::new()
            .serve(router(), listener)
            .await;
    });

    let request = format!("GET /health HTTP/1.1\r\nHost: {address}\r\nConnection: close\r\n\r\n");
    let response = send_raw(address, &request).await;
    task.abort();

    assert!(
        response.starts_with("HTTP/1.1 200"),
        "response was {response}"
    );
    assert!(
        response.contains(r#"{"status":"ok"}"#),
        "response was {response}"
    );
}

#[tokio::test]
async fn graceful_shutdown_stops_the_listener() {
    let handle = HttpServer::builder()
        .bind("127.0.0.1:0".parse().expect("address"))
        .start(router())
        .await
        .expect("server starts");
    let address = handle.local_addr();
    handle.shutdown().await.expect("graceful shutdown");
    assert!(TcpStream::connect(address).await.is_err());
}

#[tokio::test]
async fn oversized_body_returns_413_json_envelope() {
    let handle = HttpServer::builder()
        .bind("127.0.0.1:0".parse().expect("address"))
        .max_body_bytes(8)
        .start(router())
        .await
        .expect("server starts");
    let address = handle.local_addr();

    let request = format!(
        "POST /echo HTTP/1.1\r\nHost: {address}\r\nContent-Length: 32\r\nConnection: close\r\n\r\n01234567890123456789012345678901"
    );
    let response = send_raw(address, &request).await;

    assert!(
        response.starts_with("HTTP/1.1 413"),
        "response was {response}"
    );
    assert!(
        response.contains("PAYLOAD_TOO_LARGE"),
        "response was {response}"
    );
    handle.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn valid_body_reaches_the_route_handler() {
    let handle = HttpServer::builder()
        .bind("127.0.0.1:0".parse().expect("address"))
        .max_body_bytes(32)
        .start(router())
        .await
        .expect("server starts");
    let address = handle.local_addr();

    let request = format!(
        "POST /echo HTTP/1.1\r\nHost: {address}\r\nContent-Length: 4\r\nConnection: close\r\n\r\ndata"
    );
    let response = send_raw(address, &request).await;

    assert!(
        response.starts_with("HTTP/1.1 200"),
        "response was {response}"
    );
    assert!(response.contains("read:4"), "response was {response}");
    handle.shutdown().await.expect("graceful shutdown");
}

#[test]
fn invalid_bind_address_is_rejected_by_settings() {
    let settings = settings::ServerSettings {
        bind: "not-an-address".to_owned(),
        ..settings::ServerSettings::default()
    };
    let result = crate::ServerConfig::from_settings(&settings);
    assert!(result.is_err());
}

#[test]
fn partial_tls_settings_are_rejected() {
    let settings = settings::ServerSettings {
        cert_path: "cert.pem".to_owned(),
        key_path: String::new(),
        ..settings::ServerSettings::default()
    };
    let result = crate::ServerConfig::from_settings(&settings);
    assert!(result.is_err());
}

#[test]
fn missing_tls_files_surface_as_configuration_errors() {
    let config = crate::TlsConfig::new("/missing/cert.pem", "/missing/key.pem");
    let error = config.load().expect_err("missing files fail");
    assert!(matches!(error, AppError::Configuration(_)));
}
