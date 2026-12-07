use async_trait::async_trait;
use errors::AppError;

use crate::artifact::Artifact;
use crate::artifact_kind::ArtifactKind;
use crate::artifact_set::ArtifactSet;
use crate::entities::entity_emitter::EntityEmitter;
use crate::entities::module_emitter::EntitiesModuleEmitter;
use crate::entities::naming::EntityNaming;
use crate::generate_options::GenerateOptions;
use crate::generator::Generator;
use crate::rest::header::GeneratedHeader;
use crate::schema_graph::SchemaGraph;
use crate::schema_table::SchemaTable;

/// Stable generator name used by the registry, pipelines, and generated headers.
pub const GENERATOR_NAME: &str = "generator-entities";

/// Emits one sqlx row struct per table under `generated/entities`.
///
/// Output layout, relative to the configured output directory:
///
/// - `entities/<table>.rs` — one struct per table
/// - `entities/mod.rs` — module declarations plus re-exports
/// - `mod.rs` — exposes `entities` from the crate's generated root
#[derive(Debug, Clone, Default)]
pub struct EntityGenerator;

impl EntityGenerator {
    /// Builds the generator.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Emits every entity artifact synchronously.
    ///
    /// # Errors
    ///
    /// Returns a configuration error for unusable or colliding table names, and propagates
    /// emission failures.
    pub fn artifacts(
        &self,
        graph: &SchemaGraph,
        options: &GenerateOptions,
    ) -> Result<ArtifactSet, AppError> {
        let header = GeneratedHeader::new(GENERATOR_NAME, options.contract_hash().as_str());
        let modules = EntitiesModuleEmitter::new().emit_entities_root(graph, &header)?;
        let crate_root = EntitiesModuleEmitter::new().emit_crate_root(&header)?;

        let mut tables: Vec<&SchemaTable> = graph.tables().iter().collect();
        tables.sort_by(|left, right| left.name().cmp(right.name()));

        let naming = EntityNaming::new();
        let emitter = EntityEmitter::new();
        let mut set = ArtifactSet::empty();
        for table in tables {
            let stem = naming.file_stem(table.name());
            if stem.is_empty() {
                return Err(AppError::Configuration(format!(
                    "table '{}' has no usable module name",
                    table.name()
                )));
            }
            let source = emitter.emit(table, &header)?;
            set.push(Artifact::new(
                format!("entities/{stem}.rs"),
                source,
                ArtifactKind::Rust,
            ));
        }
        set.push(Artifact::new(
            "entities/mod.rs",
            modules,
            ArtifactKind::Rust,
        ));
        set.push(Artifact::new("mod.rs", crate_root, ArtifactKind::Rust));
        Ok(set)
    }
}

#[async_trait]
impl Generator for EntityGenerator {
    fn name(&self) -> &str {
        GENERATOR_NAME
    }

    async fn generate(
        &self,
        graph: &SchemaGraph,
        options: &GenerateOptions,
    ) -> Result<ArtifactSet, AppError> {
        self.artifacts(graph, options)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crate::column_type::ColumnType;
    use crate::entities::generator::EntityGenerator;
    use crate::generator::Generator;
    use crate::generator_pipeline::GeneratorPipeline;
    use crate::schema_column::SchemaColumn;
    use crate::schema_graph::SchemaGraph;
    use crate::schema_table::SchemaTable;
    use crate::testing::{BlockOn, Fixtures, TempDir};

    /// Two tables covering uuid, ciphertext, nullable, timestamptz, and numeric columns.
    fn graph() -> SchemaGraph {
        SchemaGraph::new()
            .with_table(
                SchemaTable::new("clients")
                    .with_column(
                        SchemaColumn::new("id", ColumnType::Uuid).with_primary_key(true),
                    )
                    .with_column(SchemaColumn::new("name", ColumnType::Text))
                    .with_column(SchemaColumn::new("label", ColumnType::Text).with_nullable(true))
                    .with_column(SchemaColumn::new("created_at", ColumnType::Timestamp))
                    .with_column(SchemaColumn::new("attempt", ColumnType::Integer))
                    .with_column(SchemaColumn::new("revision", ColumnType::BigInteger))
                    .with_column(SchemaColumn::new("active", ColumnType::Boolean))
                    .with_column(
                        SchemaColumn::new("control_token", ColumnType::Json).with_nullable(true),
                    ),
            )
            .with_table(
                SchemaTable::new("notes")
                    .with_column(
                        SchemaColumn::new("id", ColumnType::Uuid).with_primary_key(true),
                    )
                    .with_column(SchemaColumn::new("payload_ciphertext", ColumnType::Text))
                    .with_column(
                        SchemaColumn::new("lease_until", ColumnType::Timestamp).with_nullable(true),
                    ),
            )
    }

    /// Emits artifacts into a temporary directory.
    fn generate(dir: &TempDir) -> crate::artifact_set::ArtifactSet {
        let options = Fixtures::options(dir.path());
        EntityGenerator::new()
            .artifacts(&graph(), &options)
            .expect("fixture schema is representable")
    }

    #[test]
    fn table_names_become_pascal_structs() {
        let dir = TempDir::new();
        let set = generate(&dir);
        let notes = set
            .get("entities/notes.rs")
            .expect("notes artifact exists");
        assert!(notes.contents().contains("pub struct Note {"));
        let clients = set
            .get("entities/clients.rs")
            .expect("clients artifact exists");
        assert!(clients.contents().contains("pub struct Client {"));
    }

    #[test]
    fn ciphertext_fields_stay_string_with_doc() {
        let dir = TempDir::new();
        let set = generate(&dir);
        let notes = set
            .get("entities/notes.rs")
            .expect("notes artifact exists")
            .contents();
        assert!(notes.contains("/// Ciphertext; opaque."));
        assert!(notes.contains("pub payload_ciphertext: String"));
        assert!(!notes.contains("pub payload_ciphertext: Vec<u8>"));
    }

    #[test]
    fn nullable_columns_become_option() {
        let dir = TempDir::new();
        let set = generate(&dir);
        let clients = set
            .get("entities/clients.rs")
            .expect("clients artifact exists")
            .contents();
        assert!(clients.contains("pub label: Option<String>"));
        assert!(clients.contains("pub control_token: Option<serde_json::Value>"));
        let notes = set
            .get("entities/notes.rs")
            .expect("notes artifact exists")
            .contents();
        assert!(notes.contains("pub lease_until: Option<chrono::DateTime<Utc>>"));
    }

    #[test]
    fn timestamptz_maps_to_chrono_datetime() {
        let dir = TempDir::new();
        let set = generate(&dir);
        let clients = set
            .get("entities/clients.rs")
            .expect("clients artifact exists")
            .contents();
        assert!(clients.contains("use chrono::Utc;"));
        assert!(clients.contains("pub created_at: chrono::DateTime<Utc>"));
    }

    #[test]
    fn emits_one_file_per_table_plus_mod_files() {
        let dir = TempDir::new();
        let set = generate(&dir);
        assert_eq!(set.len(), 4);
        for path in [
            "entities/clients.rs",
            "entities/notes.rs",
            "entities/mod.rs",
            "mod.rs",
        ] {
            let artifact = set.get(path).expect("artifact is emitted");
            assert!(
                artifact.has_generated_marker(),
                "{path} must carry the @generated marker"
            );
            assert!(
                artifact
                    .contents()
                    .starts_with("// @generated by generator-entities"),
                "{path} must start with the generated header"
            );
        }
        let modules = set
            .get("entities/mod.rs")
            .expect("module root exists")
            .contents();
        assert!(modules.contains("pub mod clients;"));
        assert!(modules.contains("pub mod notes;"));
        assert!(modules.contains("pub use clients::Client;"));
    }

    #[test]
    fn output_is_deterministic_for_same_graph() {
        let dir = TempDir::new();
        let first = generate(&dir);
        let second = generate(&dir);
        assert_eq!(first, second);
        for artifact in first.artifacts() {
            let twin = second
                .get(artifact.path())
                .expect("same path is emitted twice");
            assert_eq!(artifact.contents(), twin.contents());
        }
    }

    #[test]
    fn refuses_to_overwrite_hand_edited_file() {
        let dir = TempDir::new();
        let generated = dir.path().join("entities");
        std::fs::create_dir_all(&generated).expect("entity directory is creatable");
        let target = generated.join("notes.rs");
        std::fs::write(&target, "// hand edited\n").expect("hand edit is writable");

        let pipeline = GeneratorPipeline::builder(Fixtures::options(dir.path()))
            .with_generator(Arc::new(EntityGenerator::new()))
            .expect("registration succeeds")
            .build();
        let error = BlockOn
            .run(pipeline.run(&graph()))
            .expect_err("run must refuse to clobber the hand-edited file");
        let message = error.to_string();
        assert!(
            message.contains("refusing to overwrite"),
            "unexpected error: {message}"
        );
        assert_eq!(
            std::fs::read_to_string(&target).expect("hand edit is readable"),
            "// hand edited\n"
        );
    }

    #[test]
    fn trait_generate_matches_sync_artifacts() {
        let dir = TempDir::new();
        let options = Fixtures::options(dir.path());
        let sync = EntityGenerator::new()
            .artifacts(&graph(), &options)
            .expect("sync emission succeeds");
        let asynchronous = BlockOn.run(EntityGenerator::new().generate(&graph(), &options));
        assert_eq!(sync, asynchronous.expect("async emission succeeds"));
    }
}
