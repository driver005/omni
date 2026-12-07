use std::collections::BTreeMap;
use std::sync::Arc;

use errors::AppError;

use crate::generator::Generator;

/// Named collection of generators executed by the pipeline.
#[derive(Default)]
pub struct GeneratorRegistry {
    generators: BTreeMap<String, Arc<dyn Generator>>,
}

impl GeneratorRegistry {
    /// Starts an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers one generator under its own name.
    ///
    /// # Errors
    ///
    /// Returns a conflict when a generator with the same name is already registered.
    pub fn register(&mut self, generator: Arc<dyn Generator>) -> Result<(), AppError> {
        let name = generator.name().to_owned();
        if self.generators.contains_key(&name) {
            return Err(AppError::conflict(format!(
                "generator '{name}' is already registered"
            )));
        }
        self.generators.insert(name, generator);
        Ok(())
    }

    /// Looks up a generator by name.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<Arc<dyn Generator>> {
        self.generators.get(name).cloned()
    }

    /// Registered generator names in deterministic order.
    #[must_use]
    pub fn list(&self) -> Vec<String> {
        self.generators.keys().cloned().collect()
    }

    /// Number of registered generators.
    #[must_use]
    pub fn len(&self) -> usize {
        self.generators.len()
    }

    /// Whether no generator is registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.generators.is_empty()
    }
}
