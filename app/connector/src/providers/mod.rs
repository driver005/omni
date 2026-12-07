//! One module per connector.
//!
//! Each module owns a provider's request shaping, response parsing, error mapping and credential
//! declaration. Nothing here is shared with other providers: the shared parts live in
//! `runtime` and `core`.

pub mod adyen;

pub use adyen::Adyen;
