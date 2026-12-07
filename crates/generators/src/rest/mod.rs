//! REST generation: routes, OpenAPI document, worker client, and models.

mod client_emitter;
mod generator;
pub(crate) mod header;
mod models_emitter;
mod naming;
mod openapi_emitter;
mod routes_emitter;
mod rust_source;
mod tables_emitter;

pub use generator::RestGenerator;
