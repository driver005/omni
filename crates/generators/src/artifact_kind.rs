use serde::{Deserialize, Serialize};

/// Language/format of a generated artifact, used for diagnostics and filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    /// A Rust source file.
    Rust,
    /// A JSON document, such as an OpenAPI description.
    Json,
    /// A SQL migration or query file.
    Sql,
}
