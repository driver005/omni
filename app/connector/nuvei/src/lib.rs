//! Nuvei connector over the provider-neutral `connector` surface.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Nuvei `/ppp`
//! calls and normalizes Nuvei failures into [`connector::ConnectorError`]. Credentials and
//! payment tokens are never logged.

mod nuvei_connector;
mod nuvei_connector_builder;

pub use nuvei_connector::{DEFAULT_NUVEI_BASE_URL, NuveiConnector};
pub use nuvei_connector_builder::NuveiConnectorBuilder;
