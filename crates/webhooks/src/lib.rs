//! Worker result webhooks: HMAC signing plus a bounded delivery client.
//!
//! The signature covers the task id, the success flag, both ciphertext fields and every
//! control token field. Ciphertext is opaque and is never logged.

mod webhook_client;
mod webhook_client_builder;
mod webhook_signer;

pub use webhook_client::WebhookClient;
pub use webhook_client_builder::WebhookClientBuilder;
pub use webhook_signer::WebhookSigner;
