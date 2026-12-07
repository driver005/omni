//! ACH connector over the provider-neutral [`connector::Connector`] surface.
//!
//! The API key is never serialized or logged; request bodies carry the caller's idempotency
//! key and every call authenticates with a bearer token against a configurable bank gateway.

mod ach_connector;
mod ach_connector_builder;
mod ach_error;

pub use ach_connector::{AchConnector, DEFAULT_ACH_BASE_URL, DEFAULT_ACH_CURRENCY};
pub use ach_connector_builder::AchConnectorBuilder;
