//! Affirm connector over the provider-neutral `connector` surface.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Affirm
//! `/transactions` calls and normalizes Affirm failures into [`connector::ConnectorError`].
//! Keys and payment tokens are never logged.

mod affirm_connector;
mod affirm_connector_builder;

pub use affirm_connector::{AffirmConnector, DEFAULT_AFFIRM_BASE_URL};
pub use affirm_connector_builder::AffirmConnectorBuilder;
