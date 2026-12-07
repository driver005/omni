use async_trait::async_trait;
use errors::AppError;

use crate::artifact_set::ArtifactSet;
use crate::generate_options::GenerateOptions;
use crate::schema_graph::SchemaGraph;

/// A protocol-specific code generator plugged into the pipeline.
///
/// Implementations are object-safe (`Arc<dyn Generator>`) and must be deterministic: the same
/// graph and options always produce byte-identical artifacts.
#[async_trait]
pub trait Generator: Send + Sync {
    /// Stable short name used in registry lookups and logs.
    fn name(&self) -> &str;

    /// Produces every artifact for this generator without touching the filesystem.
    ///
    /// # Errors
    ///
    /// Returns an error when the schema cannot be represented by this generator.
    async fn generate(
        &self,
        graph: &SchemaGraph,
        options: &GenerateOptions,
    ) -> Result<ArtifactSet, AppError>;
}
