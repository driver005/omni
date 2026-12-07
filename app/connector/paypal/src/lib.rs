//! PayPal connector: order authorization, capture, void, refund, and payout.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into PayPal REST
//! calls and normalizes PayPal error bodies into [`connector::ConnectorError`]. Client
//! secrets and access tokens are never logged.

mod paypal_amount;
mod paypal_connector;
mod paypal_connector_builder;
mod paypal_error_mapper;

pub use paypal_amount::PayPalAmount;
pub use paypal_connector::{DEFAULT_PAYPAL_BASE_URL, PayPalConnector};
pub use paypal_connector_builder::PayPalConnectorBuilder;
pub use paypal_error_mapper::PayPalErrorMapper;
