use std::collections::BTreeSet;
use std::fmt::Write;

use errors::AppError;

use crate::entities::naming::EntityNaming;
use crate::rest::header::GeneratedHeader;
use crate::schema_graph::SchemaGraph;

/// Emits the module wiring for generated entities.
///
/// Two files are produced: the `entities/mod.rs` root that declares and re-exports every
/// table module, and the `mod.rs` one level up that exposes that root from the crate.
#[derive(Debug, Clone, Copy, Default)]
pub struct EntitiesModuleEmitter;

impl EntitiesModuleEmitter {
    /// Builds the emitter.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Renders `entities/mod.rs` for every table in the graph.
    ///
    /// Modules are sorted by table name, so declaration order in the SQL does not change the
    /// emitted bytes.
    ///
    /// # Errors
    ///
    /// Returns a configuration error when two tables map to the same module name, and an
    /// internal error if writing into the source buffer fails.
    pub fn emit_entities_root(
        &self,
        graph: &SchemaGraph,
        header: &GeneratedHeader,
    ) -> Result<String, AppError> {
        let naming = EntityNaming::new();
        let mut seen = BTreeSet::new();
        let mut seen_types = BTreeSet::new();
        let mut modules = Vec::with_capacity(graph.tables().len());
        for table in graph.tables() {
            let stem = naming.file_stem(table.name());
            if stem.is_empty() {
                return Err(AppError::Configuration(format!(
                    "table '{}' has no usable module name",
                    table.name()
                )));
            }
            if !seen.insert(stem.clone()) {
                return Err(AppError::Configuration(format!(
                    "table name '{}' collides with another generated module",
                    table.name()
                )));
            }
            let type_name = naming.type_name(table.name());
            if !seen_types.insert(type_name.clone()) {
                return Err(AppError::Configuration(format!(
                    "table name '{}' collides with another generated struct",
                    table.name()
                )));
            }
            modules.push((stem, type_name));
        }
        modules.sort_by(|left, right| left.0.cmp(&right.0));

        let mut source = String::new();
        writeln!(source, "{}", header.comment_line())
            .map_err(|error| AppError::Internal(error.to_string()))?;
        source.push_str("//! Generated entity modules, one per schema table.\n");
        for (stem, _) in &modules {
            writeln!(source, "\npub mod {stem};")
                .map_err(|error| AppError::Internal(error.to_string()))?;
        }
        for (stem, type_name) in &modules {
            writeln!(source, "pub use {stem}::{type_name};")
                .map_err(|error| AppError::Internal(error.to_string()))?;
        }
        Ok(source)
    }

    /// Renders the root `mod.rs` that exposes the entities root.
    ///
    /// # Errors
    ///
    /// Returns an internal error if writing into the source buffer fails.
    pub fn emit_crate_root(&self, header: &GeneratedHeader) -> Result<String, AppError> {
        let mut source = String::new();
        writeln!(source, "{}", header.comment_line())
            .map_err(|error| AppError::Internal(error.to_string()))?;
        source.push_str("//! Generated database entities derived from the SQL migrations.\n\n");
        source.push_str("pub mod entities;\n");
        Ok(source)
    }
}

#[cfg(test)]
mod tests {
    use super::EntitiesModuleEmitter;
    use crate::rest::header::GeneratedHeader;
    use crate::schema_graph::SchemaGraph;
    use crate::schema_table::SchemaTable;

    #[test]
    fn modules_are_sorted_and_reexported() {
        let graph = SchemaGraph::new()
            .with_table(SchemaTable::new("workflows"))
            .with_table(SchemaTable::new("api_keys"));
        let source = EntitiesModuleEmitter::new()
            .emit_entities_root(&graph, &GeneratedHeader::new("generator-entities", "cafe"))
            .expect("emission succeeds");
        let api = source.find("pub mod api_keys;").expect("api_keys module");
        let workflows = source.find("pub mod workflows;").expect("workflows module");
        assert!(api < workflows, "modules must be sorted");
        assert!(source.contains("pub use api_keys::ApiKey;"));
        assert!(source.contains("pub use workflows::Workflow;"));
    }
}
