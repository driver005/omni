use std::path::PathBuf;

use contracts::ContractHash;
use errors::AppError;

use crate::generate_options::GenerateOptions;

/// Fluent builder for [`GenerateOptions`]; the only way to construct validated options.
#[derive(Debug, Clone)]
pub struct GenerateOptionsBuilder {
    output_dir: PathBuf,
    contract_hash: ContractHash,
    crate_name: String,
    base_path: String,
}

impl GenerateOptionsBuilder {
    /// Starts with defaults: `.`, an `unknown` hash, crate `api`, base path `/v1`.
    #[must_use]
    pub fn new() -> Self {
        let defaults = GenerateOptions::default();
        Self {
            output_dir: defaults.output_dir().clone(),
            contract_hash: defaults.contract_hash().clone(),
            crate_name: defaults.crate_name().to_owned(),
            base_path: defaults.base_path().to_owned(),
        }
    }

    /// Sets the artifact output directory.
    #[must_use]
    pub fn output_dir(mut self, output_dir: impl Into<PathBuf>) -> Self {
        self.output_dir = output_dir.into();
        self
    }

    /// Sets the contract hash stamped into every generated header.
    #[must_use]
    pub fn contract_hash(mut self, contract_hash: ContractHash) -> Self {
        self.contract_hash = contract_hash;
        self
    }

    /// Sets the crate name used in headers and the OpenAPI `info.title`.
    #[must_use]
    pub fn crate_name(mut self, crate_name: impl Into<String>) -> Self {
        self.crate_name = crate_name.into();
        self
    }

    /// Sets the route base path, for example `/v1`.
    #[must_use]
    pub fn base_path(mut self, base_path: impl Into<String>) -> Self {
        self.base_path = base_path.into();
        self
    }

    /// Validates the accumulated values and produces the options.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when the crate name is empty or the base path does not
    /// start with `/`.
    pub fn build(self) -> Result<GenerateOptions, AppError> {
        let crate_name = self.crate_name.trim().to_owned();
        if crate_name.is_empty() {
            return Err(AppError::Configuration(
                "generate options require a non-empty crate name".to_owned(),
            ));
        }
        let base_path = self.base_path.trim().to_owned();
        if !base_path.starts_with('/') {
            return Err(AppError::Configuration(format!(
                "base path '{base_path}' must start with '/'"
            )));
        }
        Ok(GenerateOptions::from_parts(
            self.output_dir,
            self.contract_hash,
            crate_name,
            base_path,
        ))
    }
}

impl Default for GenerateOptionsBuilder {
    fn default() -> Self {
        Self::new()
    }
}
