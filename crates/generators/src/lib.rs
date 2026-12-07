//! Protocol-agnostic code generation pipeline.
//!
//! A [`Generator`] turns a [`SchemaGraph`] plus [`GenerateOptions`] into an [`ArtifactSet`];
//! [`GeneratorPipeline`] runs every registered generator and writes the artifacts to disk. The
//! REST protocol lives in [`rest`].
//!
//! The upstream `schema` crate is still landing, so this crate owns [`SchemaGraph`] as a
//! mirror of its table/column shape. Both sides share the same JSON form.

mod artifact;
mod artifact_kind;
mod artifact_set;
mod column_type;
pub mod entities;
mod generate_options;
mod generate_options_builder;
mod generation_outcome;
mod generator;
mod generator_pipeline;
mod generator_registry;
mod pipeline_builder;
pub mod rest;
mod schema_adapter;
mod schema_column;
mod schema_foreign_key;
mod schema_graph;
mod schema_graph_view;
mod schema_table;

pub use artifact::{Artifact, GENERATED_MARKER};
pub use artifact_kind::ArtifactKind;
pub use artifact_set::ArtifactSet;
pub use column_type::ColumnType;
pub use generate_options::GenerateOptions;
pub use generate_options_builder::GenerateOptionsBuilder;
pub use generation_outcome::GenerationOutcome;
pub use generator::Generator;
pub use generator_pipeline::GeneratorPipeline;
pub use generator_registry::GeneratorRegistry;
pub use pipeline_builder::GeneratorPipelineBuilder;
pub use schema_adapter::SchemaAdapter;
pub use schema_column::SchemaColumn;
pub use schema_foreign_key::SchemaForeignKey;
pub use schema_graph::SchemaGraph;
pub use schema_graph_view::SchemaGraphView;
pub use schema_table::SchemaTable;

#[cfg(test)]
mod testing;

/// Alias matching the brief's `GeneratorSchema` name; the graph is the schema.
pub type GeneratorSchema = SchemaGraph;
