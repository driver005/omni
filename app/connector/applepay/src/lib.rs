//! Apple Pay connector over the provider-neutral [`connector::Connector`] surface.
//!
//! The connector forwards a wallet payment token to a configurable gateway. The secret key is
//! never serialized or logged; every request carries the caller's idempotency key and a bearer
//! authorization header.

mod applepay_connector;
mod applepay_connector_builder;
mod applepay_error;

pub use applepay_connector::{ApplePayConnector, DEFAULT_APPLEPAY_BASE_URL};
pub use applepay_connector_builder::ApplePayConnectorBuilder;
