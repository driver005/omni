//! Klarna connector: order authorization, capture, void, refund, and dispute capability.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Klarna checkout
//! and order-management calls and normalizes Klarna error bodies into
//! [`connector::ConnectorError`]. Passwords and derived authorization values are never logged.

mod klarna_connector;
mod klarna_connector_builder;
mod klarna_error_mapper;

pub use klarna_connector::{DEFAULT_KLARNA_BASE_URL, KlarnaConnector};
pub use klarna_connector_builder::KlarnaConnectorBuilder;
pub use klarna_error_mapper::KlarnaErrorMapper;
