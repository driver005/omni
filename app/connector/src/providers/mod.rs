//! One module per connector.
//!
//! Each module owns a provider's request shaping, response parsing, error mapping and credential
//! declaration. Nothing here is shared with other providers: the shared parts live in
//! `runtime` and `core`.

pub mod ach;
pub mod adyen;
pub mod affirm;
pub mod applepay;
pub mod authorize_net;
pub mod braintree;
pub mod checkout;
pub mod googlepay;
pub mod klarna;
pub mod mollie;
pub mod nuvei;
pub mod paypal;
pub mod rapyd;
pub mod sepa;
pub mod shift4;
pub mod square;
pub mod stripe;
pub mod worldpay;

pub use ach::Ach;
pub use adyen::Adyen;
pub use affirm::Affirm;
pub use applepay::ApplePay;
pub use authorize_net::AuthorizeNet;
pub use braintree::Braintree;
pub use checkout::Checkout;
pub use googlepay::GooglePay;
pub use klarna::Klarna;
pub use mollie::Mollie;
pub use nuvei::Nuvei;
pub use paypal::PayPal;
pub use rapyd::Rapyd;
pub use sepa::Sepa;
pub use shift4::Shift4;
pub use square::Square;
pub use stripe::Stripe;
pub use worldpay::Worldpay;
