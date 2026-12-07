use errors::AppError;
use serde::{Deserialize, Serialize};

use crate::core::capability::Capability;
use crate::core::connector_manifest_builder::ConnectorManifestBuilder;

/// Static description of a connector: identity, reach, capabilities, and mode.
///
/// The manifest is the only connector data the control plane needs to route work. It is
/// validated when built so a malformed manifest never reaches a worker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectorManifest {
    id: String,
    display_name: String,
    currencies: Vec<String>,
    countries: Vec<String>,
    capabilities: Vec<Capability>,
    sandbox: bool,
}

impl ConnectorManifest {
    /// Starts a manifest builder.
    #[must_use]
    pub fn builder() -> ConnectorManifestBuilder {
        ConnectorManifestBuilder::new()
    }

    /// Assembles a manifest from validated builder fields.
    pub(crate) fn from_parts(
        id: String,
        display_name: String,
        currencies: Vec<String>,
        countries: Vec<String>,
        capabilities: Vec<Capability>,
        sandbox: bool,
    ) -> Self {
        Self {
            id,
            display_name,
            currencies,
            countries,
            capabilities,
            sandbox,
        }
    }

    /// Stable connector identifier, for example `stripe`.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Human-readable connector name.
    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Supported ISO-4217 currency codes in uppercase.
    #[must_use]
    pub fn currencies(&self) -> &[String] {
        &self.currencies
    }

    /// Supported ISO-3166 alpha-2 country codes in uppercase.
    #[must_use]
    pub fn countries(&self) -> &[String] {
        &self.countries
    }

    /// Operations this connector implements.
    #[must_use]
    pub fn capabilities(&self) -> &[Capability] {
        &self.capabilities
    }

    /// Whether this connector points at a provider sandbox.
    #[must_use]
    pub fn sandbox(&self) -> bool {
        self.sandbox
    }

    /// Whether `capability` is advertised by this connector.
    #[must_use]
    pub fn supports(&self, capability: Capability) -> bool {
        self.capabilities.contains(&capability)
    }

    /// Validates every field and returns the first structural problem.
    pub fn validate(&self) -> Result<(), AppError> {
        if self.id.trim().is_empty() {
            return Err(AppError::bad_request("connector id is required"));
        }
        if self.id.len() > 64 {
            return Err(AppError::bad_request("connector id is too long"));
        }
        if self.display_name.trim().is_empty() {
            return Err(AppError::bad_request("connector display name is required"));
        }
        if self.currencies.is_empty() {
            return Err(AppError::bad_request(
                "connector must advertise at least one currency",
            ));
        }
        for currency in &self.currencies {
            if currency.len() != 3 || !currency.chars().all(|value| value.is_ascii_uppercase()) {
                return Err(AppError::bad_request(format!(
                    "currency code is not uppercase ISO-4217: {currency}"
                )));
            }
        }
        if self.countries.is_empty() {
            return Err(AppError::bad_request(
                "connector must advertise at least one country",
            ));
        }
        for country in &self.countries {
            if country.len() != 2 || !country.chars().all(|value| value.is_ascii_uppercase()) {
                return Err(AppError::bad_request(format!(
                    "country code is not uppercase ISO-3166 alpha-2: {country}"
                )));
            }
        }
        if self.capabilities.is_empty() {
            return Err(AppError::bad_request(
                "connector must advertise at least one capability",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::core::capability::Capability;
    use crate::core::connector_manifest::ConnectorManifest;

    fn manifest() -> ConnectorManifest {
        ConnectorManifest::builder()
            .id("stripe")
            .display_name("Stripe")
            .currency("USD")
            .country("US")
            .capability(Capability::Authorize)
            .build()
            .expect("manifest")
    }

    #[test]
    fn valid_manifest_reports_capabilities() {
        let manifest = manifest();
        assert_eq!(manifest.id(), "stripe");
        assert!(manifest.supports(Capability::Authorize));
        assert!(!manifest.supports(Capability::Refund));
        assert!(manifest.validate().is_ok());
    }

    #[test]
    fn rejects_missing_identity() {
        let error = ConnectorManifest::builder()
            .display_name("Stripe")
            .build()
            .expect_err("missing id");
        assert!(error.to_string().contains("connector id"));
    }

    #[test]
    fn rejects_lowercase_currency() {
        let error = ConnectorManifest::builder()
            .id("stripe")
            .display_name("Stripe")
            .currency("usd")
            .country("US")
            .capability(Capability::Authorize)
            .build()
            .expect_err("currency");
        assert!(error.to_string().contains("currency"));
    }

    #[test]
    fn rejects_empty_capabilities() {
        let error = ConnectorManifest::builder()
            .id("stripe")
            .display_name("Stripe")
            .currency("USD")
            .country("US")
            .build()
            .expect_err("capabilities");
        assert!(error.to_string().contains("capability"));
    }
}
