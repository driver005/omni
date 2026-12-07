//! Worldpay connector over the provider-neutral `connector` surface.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Worldpay
//! `/payments` calls and normalizes Worldpay failures into [`connector::ConnectorError`].
//! Secrets and payment tokens are never logged.

mod worldpay_connector;
mod worldpay_connector_builder;

pub use worldpay_connector::{DEFAULT_WORLDPAY_BASE_URL, WorldpayConnector};
pub use worldpay_connector_builder::WorldpayConnectorBuilder;
