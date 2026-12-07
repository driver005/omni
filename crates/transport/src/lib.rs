//! axum-server based HTTP server for the routing crate.
//!
//! Plain connections serve HTTP/1 only. Connections accepted on a TLS listener advertise HTTP/2
//! through ALPN and serve HTTP/2 only. Request bodies are capped with
//! `tower_http::limit::RequestBodyLimitLayer`; oversized bodies produce the workspace `413` JSON
//! envelope.

mod http_server;
mod server_config;
mod server_handle;
mod tls_config;

pub use http_server::HttpServer;
pub use server_config::ServerConfig;
pub use server_handle::ServerHandle;
pub use tls_config::TlsConfig;

#[cfg(test)]
mod tests;
