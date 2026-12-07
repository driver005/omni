use std::sync::Arc;

use errors::AppError;

use crate::generate_options::GenerateOptions;
use crate::generator::Generator;
use crate::generator_pipeline::GeneratorPipeline;
use crate::generator_registry::GeneratorRegistry;

/// Fluent builder for [`GeneratorPipeline`].
pub struct GeneratorPipelineBuilder {
    options: GenerateOptions,
    registry: GeneratorRegistry,
}

impl GeneratorPipelineBuilder {
    /// Starts a builder for the given options.
    #[must_use]
    pub fn new(options: GenerateOptions) -> Self {
        Self {
            options,
            registry: GeneratorRegistry::new(),
        }
    }

    /// Registers one generator.
    ///
    /// # Errors
    ///
    /// Returns a conflict when a generator with the same name is already registered.
    pub fn with_generator(mut self, generator: Arc<dyn Generator>) -> Result<Self, AppError> {
        self.registry.register(generator)?;
        Ok(self)
    }

    /// Finishes the pipeline.
    #[must_use]
    pub fn build(self) -> GeneratorPipeline {
        GeneratorPipeline::from_parts(self.registry, self.options)
    }
}
