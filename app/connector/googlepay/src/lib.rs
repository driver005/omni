//! Google Pay connector over the provider-neutral [`connector::Connector`] surface.
//!
//! The connector forwards a wallet payment token to a configurable gateway. The secret key is
//! never serialized or logged; every request carries the caller's idempotency key and a bearer
//! authorization header.

mod googlepay_connector;
mod googlepay_connector_builder;
mod googlepay_error;

pub use googlepay_connector::{DEFAULT_GOOGLEPAY_BASE_URL, GooglePayConnector};
pub use googlepay_connector_builder::GooglePayConnectorBuilder;
