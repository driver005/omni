//! Shift4 connector over the provider-neutral `connector` surface.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Shift4
//! `/charges` and `/refunds` calls and normalizes Shift4 failures into
//! [`connector::ConnectorError`]. Secrets and payment tokens are never logged.

mod shift4_connector;
mod shift4_connector_builder;

pub use shift4_connector::{DEFAULT_SHIFT4_BASE_URL, Shift4Connector};
pub use shift4_connector_builder::Shift4ConnectorBuilder;
