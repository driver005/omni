//! Mollie connector: payment authorization, capture, void, and refund.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Mollie `/v2`
//! calls and normalizes Mollie error bodies into [`connector::ConnectorError`]. API keys and
//! payment tokens are never logged.

mod mollie_amount;
mod mollie_connector;
mod mollie_connector_builder;
mod mollie_error_mapper;

pub use mollie_amount::MollieAmount;
pub use mollie_connector::{DEFAULT_MOLLIE_BASE_URL, MollieConnector};
pub use mollie_connector_builder::MollieConnectorBuilder;
pub use mollie_error_mapper::MollieErrorMapper;
