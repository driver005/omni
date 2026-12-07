use std::path::PathBuf;

/// Result of one full pipeline run.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GenerationOutcome {
    generators: Vec<String>,
    written: Vec<PathBuf>,
}

impl GenerationOutcome {
    /// Builds an outcome from the generators that ran and the files written.
    #[must_use]
    pub fn new(generators: Vec<String>, written: Vec<PathBuf>) -> Self {
        Self {
            generators,
            written,
        }
    }

    /// Names of the generators that ran, in execution order.
    #[must_use]
    pub fn generators(&self) -> &[String] {
        &self.generators
    }

    /// Absolute or output-relative paths written during the run.
    #[must_use]
    pub fn written(&self) -> &[PathBuf] {
        &self.written
    }

    /// Number of files written.
    #[must_use]
    pub fn written_count(&self) -> usize {
        self.written.len()
    }
}
