//! Adyen connector over the provider-neutral `connector` surface.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Adyen
//! `/v71` calls and normalizes Adyen failures into [`connector::ConnectorError`].
//! Secrets and payment tokens are never logged.

mod adyen_connector;
mod adyen_connector_builder;

pub use adyen_connector::{AdyenConnector, DEFAULT_ADYEN_BASE_URL, DEFAULT_ADYEN_MERCHANT_ACCOUNT};
pub use adyen_connector_builder::AdyenConnectorBuilder;
