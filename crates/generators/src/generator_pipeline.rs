use std::sync::Arc;

use errors::AppError;

use crate::generate_options::GenerateOptions;
use crate::generation_outcome::GenerationOutcome;
use crate::generator::Generator;
use crate::generator_registry::GeneratorRegistry;
use crate::pipeline_builder::GeneratorPipelineBuilder;
use crate::schema_graph::SchemaGraph;

/// Runs registered generators and writes their artifacts under the output directory.
///
/// A file is only overwritten when it already carries the `@generated` marker, so hand-edited
/// output fails the run instead of being silently clobbered.
pub struct GeneratorPipeline {
    registry: GeneratorRegistry,
    options: GenerateOptions,
}

impl GeneratorPipeline {
    /// Starts a fluent pipeline builder for the given options.
    #[must_use]
    pub fn builder(options: GenerateOptions) -> GeneratorPipelineBuilder {
        GeneratorPipelineBuilder::new(options)
    }

    /// Builds a pipeline with no generators registered.
    #[must_use]
    pub fn new(options: GenerateOptions) -> Self {
        Self {
            registry: GeneratorRegistry::new(),
            options,
        }
    }

    /// Builds a pipeline from an already populated registry.
    #[must_use]
    pub(crate) fn from_parts(registry: GeneratorRegistry, options: GenerateOptions) -> Self {
        Self { registry, options }
    }

    /// Registers a generator on an existing pipeline.
    ///
    /// # Errors
    ///
    /// Returns a conflict when a generator with the same name is already registered.
    pub fn register(&mut self, generator: Arc<dyn Generator>) -> Result<(), AppError> {
        self.registry.register(generator)
    }

    /// Configured options.
    #[must_use]
    pub fn options(&self) -> &GenerateOptions {
        &self.options
    }

    /// Registered generator names.
    #[must_use]
    pub fn generators(&self) -> Vec<String> {
        self.registry.list()
    }

    /// Generates and writes every artifact for every registered generator.
    ///
    /// # Errors
    ///
    /// Returns an error when a generator fails, an artifact path escapes the output directory,
    /// or an existing target file lacks the `@generated` marker.
    pub async fn run(&self, graph: &SchemaGraph) -> Result<GenerationOutcome, AppError> {
        let mut ran = Vec::new();
        let mut written = Vec::new();

        for name in self.registry.list() {
            let Some(generator) = self.registry.get(&name) else {
                return Err(AppError::Internal(format!(
                    "generator '{name}' disappeared from the registry"
                )));
            };
            let artifacts = generator.generate(graph, &self.options).await?;
            artifacts.validate()?;
            for artifact in artifacts.artifacts() {
                let relative = artifact.validate_path()?;
                let target = self.options.output_dir().join(&relative);
                if target.exists() {
                    let existing = std::fs::read_to_string(&target).map_err(|error| {
                        AppError::Storage(format!(
                            "failed to read existing artifact '{}': {error}",
                            target.display()
                        ))
                    })?;
                    if !existing.contains(crate::artifact::GENERATED_MARKER) {
                        return Err(AppError::conflict(format!(
                            "refusing to overwrite '{}': missing {} marker",
                            target.display(),
                            crate::artifact::GENERATED_MARKER
                        )));
                    }
                }
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent).map_err(|error| {
                        AppError::Storage(format!(
                            "failed to create directory '{}': {error}",
                            parent.display()
                        ))
                    })?;
                }
                std::fs::write(&target, artifact.contents()).map_err(|error| {
                    AppError::Storage(format!(
                        "failed to write artifact '{}': {error}",
                        target.display()
                    ))
                })?;
                written.push(target);
            }
            ran.push(name);
        }

        Ok(GenerationOutcome::new(ran, written))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::artifact::Artifact;
    use crate::artifact_kind::ArtifactKind;
    use crate::generator::Generator;
    use crate::generator_pipeline::GeneratorPipeline;
    use crate::generator_registry::GeneratorRegistry;
    use crate::rest::RestGenerator;
    use crate::testing::{BlockOn, FakeGenerator, Fixtures, TempDir};

    /// Builds a pipeline with the REST generator for a temporary output directory.
    fn rest_pipeline(dir: &TempDir) -> GeneratorPipeline {
        let options = Fixtures::options(dir.path());
        let generator: Arc<dyn Generator> = Arc::new(RestGenerator::new());
        GeneratorPipeline::builder(options)
            .with_generator(generator)
            .expect("first registration succeeds")
            .build()
    }

    #[test]
    fn run_is_idempotent() {
        let dir = TempDir::new();
        let pipeline = rest_pipeline(&dir);
        let graph = Fixtures::notes_graph();

        let first = BlockOn
            .run(pipeline.run(&graph))
            .expect("first run succeeds");
        assert_eq!(first.written_count(), 5);
        let mut before = Vec::new();
        for path in first.written() {
            before.push(std::fs::read_to_string(path).expect("written file is readable"));
        }

        let second = BlockOn
            .run(pipeline.run(&graph))
            .expect("second run succeeds");
        assert_eq!(second.written(), first.written());
        for (path, original) in second.written().iter().zip(&before) {
            let current = std::fs::read_to_string(path).expect("rewritten file is readable");
            assert_eq!(
                &current,
                original,
                "{} must be deterministic",
                path.display()
            );
        }
    }

    #[test]
    fn refuses_to_overwrite_hand_edited_file() {
        let dir = TempDir::new();
        let generated = dir.path().join("generated");
        std::fs::create_dir_all(&generated).expect("generated directory is creatable");
        let target = generated.join("openapi.json");
        std::fs::write(&target, "{\"hand\": \"edited\"}\n").expect("hand edit is writable");

        let error = BlockOn
            .run(rest_pipeline(&dir).run(&Fixtures::notes_graph()))
            .expect_err("run must refuse to clobber the hand-edited file");
        let message = error.to_string();
        assert!(
            message.contains("refusing to overwrite"),
            "unexpected error: {message}"
        );
        assert!(
            message.contains("@generated"),
            "unexpected error: {message}"
        );
        assert_eq!(
            std::fs::read_to_string(&target).expect("hand edit is readable"),
            "{\"hand\": \"edited\"}\n"
        );
    }

    #[test]
    fn rejects_path_traversal_artifacts() {
        let dir = TempDir::new();
        let options = Fixtures::options(dir.path());
        let escape = FakeGenerator::new(
            "escape",
            vec![Artifact::new(
                "../escaped.rs",
                "// @generated\n",
                ArtifactKind::Rust,
            )],
        );
        let pipeline = GeneratorPipeline::builder(options)
            .with_generator(Arc::new(escape))
            .expect("registration succeeds")
            .build();

        let error = BlockOn
            .run(pipeline.run(&Fixtures::notes_graph()))
            .expect_err("traversal must be rejected");
        assert!(error.to_string().contains("must not escape"));
        assert!(
            !dir.path()
                .parent()
                .expect("has parent")
                .join("escaped.rs")
                .exists()
        );
    }

    #[test]
    fn rejects_absolute_artifact_paths() {
        let dir = TempDir::new();
        let absolute = FakeGenerator::new(
            "absolute",
            vec![Artifact::new(
                "/tmp/opencode/absolute.rs",
                "// @generated\n",
                ArtifactKind::Rust,
            )],
        );
        let pipeline = GeneratorPipeline::builder(Fixtures::options(dir.path()))
            .with_generator(Arc::new(absolute))
            .expect("registration succeeds")
            .build();

        let error = BlockOn
            .run(pipeline.run(&Fixtures::notes_graph()))
            .expect_err("absolute path must be rejected");
        assert!(error.to_string().contains("must be relative"));
    }

    #[test]
    fn registry_rejects_duplicate_names() {
        let mut registry = GeneratorRegistry::new();
        let generator: Arc<dyn Generator> = Arc::new(RestGenerator::new());
        registry
            .register(generator.clone())
            .expect("first registration succeeds");
        let error = registry
            .register(generator)
            .expect_err("duplicate registration fails");
        assert!(error.to_string().contains("already registered"));
        assert_eq!(registry.list(), vec!["generator-rest".to_owned()]);
    }
}
