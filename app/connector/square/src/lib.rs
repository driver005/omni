//! Square connector over the provider-neutral [`connector::Connector`] surface.
//!
//! The access token is never serialized or logged; request bodies carry the caller's
//! idempotency key and every call pins `Square-Version` so provider behavior stays stable.

mod square_connector;
mod square_connector_builder;
mod square_error;

pub use square_connector::{DEFAULT_SQUARE_BASE_URL, SQUARE_VERSION, SquareConnector};
pub use square_connector_builder::SquareConnectorBuilder;
