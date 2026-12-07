//! Braintree connector: transaction authorization, capture, void, and refund.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into the deterministic
//! Braintree JSON API and normalizes Braintree error bodies into
//! [`connector::ConnectorError`]. Private keys and derived authorization values are never
//! logged.

mod braintree_amount;
mod braintree_connector;
mod braintree_connector_builder;
mod braintree_error_mapper;

pub use braintree_amount::BraintreeAmount;
pub use braintree_connector::{BraintreeConnector, DEFAULT_BRAINTREE_BASE_URL};
pub use braintree_connector_builder::BraintreeConnectorBuilder;
pub use braintree_error_mapper::BraintreeErrorMapper;
