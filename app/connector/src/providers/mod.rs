//! One module per connector.
//!
//! Each module owns a provider's request shaping, response parsing, error mapping and credential
//! declaration. Nothing here is shared with other providers: the shared parts live in
//! `runtime` and `core`.

pub mod adyen;
pub mod affirm;
pub mod authorize_net;
pub mod braintree;
pub mod checkout;

pub use adyen::Adyen;
pub use affirm::Affirm;
pub use authorize_net::AuthorizeNet;
pub use braintree::Braintree;
pub use checkout::Checkout;
