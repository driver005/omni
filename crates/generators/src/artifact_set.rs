use errors::AppError;
use serde::{Deserialize, Serialize};

use crate::artifact::Artifact;

/// Ordered collection of artifacts emitted by one generator run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactSet {
    artifacts: Vec<Artifact>,
}

impl ArtifactSet {
    /// Builds an artifact set from an existing vector.
    #[must_use]
    pub fn new(artifacts: Vec<Artifact>) -> Self {
        Self { artifacts }
    }

    /// An empty artifact set.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    /// Adds one artifact, keeping insertion order.
    pub fn push(&mut self, artifact: Artifact) {
        self.artifacts.push(artifact);
    }

    /// All artifacts in insertion order.
    #[must_use]
    pub fn artifacts(&self) -> &[Artifact] {
        &self.artifacts
    }

    /// Number of artifacts in the set.
    #[must_use]
    pub fn len(&self) -> usize {
        self.artifacts.len()
    }

    /// Whether the set holds no artifacts.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.artifacts.is_empty()
    }

    /// Looks up an artifact by its relative output path.
    #[must_use]
    pub fn get(&self, path: &str) -> Option<&Artifact> {
        self.artifacts
            .iter()
            .find(|artifact| artifact.path() == path)
    }

    /// Checks every artifact path for traversal before the pipeline writes anything.
    ///
    /// # Errors
    ///
    /// Propagates the path validation error of the first unsafe artifact.
    pub fn validate(&self) -> Result<(), AppError> {
        for artifact in &self.artifacts {
            artifact.validate_path()?;
        }
        Ok(())
    }
}
