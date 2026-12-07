use std::path::{Component, Path, PathBuf};

use errors::AppError;
use serde::{Deserialize, Serialize};

use crate::artifact_kind::ArtifactKind;

/// Marker every generated file must carry so the pipeline can prove it owns the file.
pub const GENERATED_MARKER: &str = "@generated";

/// One file produced by a [`crate::Generator`].
///
/// `path` is always relative to the configured output directory; [`Artifact::validate_path`]
/// rejects absolute paths and `..` traversal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artifact {
    path: String,
    contents: String,
    kind: ArtifactKind,
}

impl Artifact {
    /// Builds an artifact from a relative path, its full contents, and the artifact kind.
    #[must_use]
    pub fn new(path: impl Into<String>, contents: impl Into<String>, kind: ArtifactKind) -> Self {
        Self {
            path: path.into(),
            contents: contents.into(),
            kind,
        }
    }

    /// Relative output path of the artifact.
    #[must_use]
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Complete file contents.
    #[must_use]
    pub fn contents(&self) -> &str {
        &self.contents
    }

    /// Artifact language/format.
    #[must_use]
    pub fn kind(&self) -> ArtifactKind {
        self.kind
    }

    /// Whether the contents declare themselves generated.
    #[must_use]
    pub fn has_generated_marker(&self) -> bool {
        self.contents.contains(GENERATED_MARKER)
    }

    /// Rejects paths that are absolute, empty, or escape the output directory.
    ///
    /// # Errors
    ///
    /// Returns a bad-request error when the path is absolute, empty, or contains a `..`,
    /// root, or prefix component.
    pub fn validate_path(&self) -> Result<PathBuf, AppError> {
        if self.path.trim().is_empty() {
            return Err(AppError::bad_request("artifact path must not be empty"));
        }
        let relative = Path::new(&self.path);
        if relative.is_absolute() {
            return Err(AppError::bad_request(format!(
                "artifact path '{}' must be relative",
                self.path
            )));
        }
        for component in relative.components() {
            match component {
                Component::Normal(_) => {}
                Component::CurDir => {}
                Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                    return Err(AppError::bad_request(format!(
                        "artifact path '{}' must not escape the output directory",
                        self.path
                    )));
                }
            }
        }
        Ok(relative.to_path_buf())
    }
}
