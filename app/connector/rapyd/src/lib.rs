//! Rapyd connector over the provider-neutral `connector` surface.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into signed Rapyd
//! `/v1` calls and normalizes Rapyd failures into [`connector::ConnectorError`]. Secrets and
//! payment tokens are never logged.

mod rapyd_connector;
mod rapyd_connector_builder;
mod rapyd_salt;
mod rapyd_signature;

pub use rapyd_connector::{DEFAULT_RAPYD_BASE_URL, RapydConnector};
pub use rapyd_connector_builder::RapydConnectorBuilder;
