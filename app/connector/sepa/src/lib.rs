//! SEPA connector over the provider-neutral [`connector::Connector`] surface.
//!
//! The API key is never serialized or logged; request bodies carry the caller's idempotency
//! key and every call authenticates with a bearer token against a configurable bank gateway.

mod sepa_connector;
mod sepa_connector_builder;
mod sepa_error;

pub use sepa_connector::{DEFAULT_SEPA_BASE_URL, DEFAULT_SEPA_CURRENCY, SepaConnector};
pub use sepa_connector_builder::SepaConnectorBuilder;
