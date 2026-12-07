//! Hyper + rustls HTTP server for the routing crate.
//!
//! Plain connections serve HTTP/1. TLS connections advertise and serve HTTP/2 only. Request
//! bodies are bounded before routing and oversized bodies produce the workspace `413` JSON
//! envelope.

mod body_limit_service;
mod http_server;
mod pem_bundle;
mod server_config;
mod server_handle;
mod tls_config;

pub use http_server::HttpServer;
pub use server_config::ServerConfig;
pub use server_handle::ServerHandle;
pub use tls_config::TlsConfig;

#[cfg(test)]
mod tests;
