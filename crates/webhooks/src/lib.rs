//! Webhook delivery: HMAC signing plus bounded delivery clients.
//!
//! Two audiences share this crate. [`WebhookSigner`] signs worker results back to the control
//! plane. [`MerchantWebhookSigner`] and [`MerchantWebhookClient`] sign and deliver
//! merchant-facing events over HTTP. Ciphertext and bodies are opaque and never logged.

mod http_request;
mod http_response;
mod http_transport;
mod merchant_webhook_client;
mod merchant_webhook_client_builder;
mod merchant_webhook_signer;
mod reqwest_transport;
mod webhook_client;
mod webhook_client_builder;
mod webhook_signer;

pub use http_request::HttpRequest;
pub use http_response::HttpResponse;
pub use http_transport::HttpTransport;
pub use merchant_webhook_client::MerchantWebhookClient;
pub use merchant_webhook_client_builder::MerchantWebhookClientBuilder;
pub use merchant_webhook_signer::{DEFAULT_TOLERANCE_SECS, MerchantWebhookSigner};
pub use reqwest_transport::ReqwestTransport;
pub use webhook_client::WebhookClient;
pub use webhook_client_builder::WebhookClientBuilder;
pub use webhook_signer::WebhookSigner;
