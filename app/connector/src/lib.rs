//! One crate for every connector: provider shaping, the shared worker runtime, and one binary per
//! provider.
//!
//! A connector binary names a provider type and runs [`runtime::Worker`]. The provider supplies its
//! manifest, capabilities and credentials as associated constants, so the task namespace a process
//! claims is decided at compile time.

pub mod core;
pub mod credential_field;
pub mod credential_kind;
pub mod credential_loader;
pub mod credentials;
pub mod money_amount;
pub mod operation;
pub mod process_settings;
pub mod provider;
pub mod providers;
pub mod registry;
pub mod runtime;
pub mod settings_source;

pub use credential_field::CredentialField;
pub use credential_kind::CredentialKind;
pub use credential_loader::CredentialLoader;
pub use credentials::Credentials;
pub use money_amount::MoneyAmount;
pub use operation::Operation;
pub use process_settings::ProcessSettings;
pub use provider::Provider;
pub use registry::Registry;
pub use settings_source::SettingsSource;
