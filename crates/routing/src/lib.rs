//! Backend-agnostic route table and routing backends.
//!
//! The crate owns matching, handler contracts and the JSON error envelope. Transport crates own
//! listener setup, TLS and body limits.

mod axum_backend;
mod error_response;
mod handler;
mod health_handler;
mod hyper_service_backend;
mod method;
mod not_found_handler;
mod request_context;
mod resolution;
mod route;
mod route_meta;
mod route_node;
mod route_table;
mod route_table_builder;
mod router;
mod router_backend;
mod router_service;
mod trie_backend;

pub use axum_backend::AxumBackend;
pub use error_response::ErrorResponse;
pub use handler::Handler;
pub use health_handler::HealthHandler;
pub use hyper_service_backend::HyperServiceBackend;
pub use method::Method;
pub use not_found_handler::NotFoundHandler;
pub use request_context::RequestContext;
pub use route::Route;
pub use route_meta::RouteMeta;
pub use route_table::RouteTable;
pub use route_table_builder::RouteTableBuilder;
pub use router::Router;
pub use router_backend::RouterBackend;
pub use trie_backend::TrieBackend;

#[cfg(test)]
mod tests;
