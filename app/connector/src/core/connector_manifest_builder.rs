use errors::AppError;

use crate::core::capability::Capability;
use crate::core::connector_manifest::ConnectorManifest;

/// Builder for [`ConnectorManifest`].
///
/// Every list is validated on [`Self::build`]; empty lists are rejected rather than silently
/// producing a connector that can route nothing.
#[derive(Debug, Default, Clone)]
pub struct ConnectorManifestBuilder {
    id: Option<String>,
    display_name: Option<String>,
    currencies: Vec<String>,
    countries: Vec<String>,
    capabilities: Vec<Capability>,
    sandbox: bool,
}

impl ConnectorManifestBuilder {
    /// Starts an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the stable connector id.
    #[must_use]
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// Sets the human-readable connector name.
    #[must_use]
    pub fn display_name(mut self, value: impl Into<String>) -> Self {
        self.display_name = Some(value.into());
        self
    }

    /// Adds one uppercase ISO-4217 currency code.
    #[must_use]
    pub fn currency(mut self, value: impl Into<String>) -> Self {
        self.currencies.push(value.into());
        self
    }

    /// Adds one uppercase ISO-3166 alpha-2 country code.
    #[must_use]
    pub fn country(mut self, value: impl Into<String>) -> Self {
        self.countries.push(value.into());
        self
    }

    /// Adds one supported capability.
    #[must_use]
    pub fn capability(mut self, value: Capability) -> Self {
        self.capabilities.push(value);
        self
    }

    /// Marks the connector as pointing at a provider sandbox.
    #[must_use]
    pub fn sandbox(mut self, value: bool) -> Self {
        self.sandbox = value;
        self
    }

    /// Validates the collected fields and returns the manifest.
    pub fn build(self) -> Result<ConnectorManifest, AppError> {
        let id = self
            .id
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| AppError::bad_request("connector id is required"))?;
        let display_name = self
            .display_name
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| AppError::bad_request("connector display name is required"))?;
        let manifest = ConnectorManifest::from_parts(
            id,
            display_name,
            self.currencies,
            self.countries,
            self.capabilities,
            self.sandbox,
        );
        manifest.validate()?;
        Ok(manifest)
    }
}

#[cfg(test)]
mod tests {
    use crate::core::capability::Capability;
    use crate::core::connector_manifest_builder::ConnectorManifestBuilder;

    #[test]
    fn builder_collects_lists_and_mode() {
        let manifest = ConnectorManifestBuilder::new()
            .id("stripe")
            .display_name("Stripe")
            .currency("USD")
            .currency("EUR")
            .country("US")
            .capability(Capability::Authorize)
            .capability(Capability::Refund)
            .sandbox(true)
            .build()
            .expect("manifest");

        assert_eq!(manifest.currencies(), ["USD", "EUR"]);
        assert_eq!(manifest.countries(), ["US"]);
        assert_eq!(
            manifest.capabilities(),
            [Capability::Authorize, Capability::Refund]
        );
        assert!(manifest.sandbox());
    }
}
