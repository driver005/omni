use std::path::PathBuf;

use contracts::ContractHash;
use serde::{Deserialize, Serialize};

use crate::generate_options_builder::GenerateOptionsBuilder;

/// Inputs every generator needs: where to write, which contract was built, and how the HTTP
/// surface is named.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GenerateOptions {
    output_dir: PathBuf,
    contract_hash: ContractHash,
    crate_name: String,
    base_path: String,
}

impl GenerateOptions {
    /// Starts a fluent builder.
    #[must_use]
    pub fn builder() -> GenerateOptionsBuilder {
        GenerateOptionsBuilder::new()
    }

    /// Directory artifacts are written under.
    #[must_use]
    pub fn output_dir(&self) -> &PathBuf {
        &self.output_dir
    }

    /// Fingerprint of the schema revision this build came from.
    #[must_use]
    pub fn contract_hash(&self) -> &ContractHash {
        &self.contract_hash
    }

    /// Name of the crate the artifacts belong to, used in generated headers and documents.
    #[must_use]
    pub fn crate_name(&self) -> &str {
        &self.crate_name
    }

    /// Base path every generated route hangs off, for example `/v1`.
    #[must_use]
    pub fn base_path(&self) -> &str {
        &self.base_path
    }

    /// Joins `base_path` and a resource segment into a route path.
    #[must_use]
    pub fn route_path(&self, segment: &str) -> String {
        let base = self.base_path.trim_end_matches('/');
        format!("{base}/{segment}")
    }

    /// Assembles options from already validated parts.
    #[must_use]
    pub(crate) fn from_parts(
        output_dir: PathBuf,
        contract_hash: ContractHash,
        crate_name: String,
        base_path: String,
    ) -> Self {
        Self {
            output_dir,
            contract_hash,
            crate_name,
            base_path,
        }
    }
}

impl Default for GenerateOptions {
    fn default() -> Self {
        Self {
            output_dir: PathBuf::from("."),
            contract_hash: ContractHash::parse("unknown"),
            crate_name: "api".to_owned(),
            base_path: "/v1".to_owned(),
        }
    }
}
