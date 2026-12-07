//! Checkout.com connector over the provider-neutral `connector` surface.
//!
//! The connector translates typed [`connector::ConnectorRequest`] values into Checkout.com
//! calls and normalizes provider failures into [`connector::ConnectorError`]. Secrets and
//! payment tokens are never logged.

mod checkout_connector;
mod checkout_connector_builder;

pub use checkout_connector::{CheckoutConnector, DEFAULT_CHECKOUT_BASE_URL};
pub use checkout_connector_builder::CheckoutConnectorBuilder;
