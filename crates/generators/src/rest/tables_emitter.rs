use std::fmt::Write;

use errors::AppError;

use crate::column_type::ColumnType;
use crate::rest::header::GeneratedHeader;
use crate::schema_column::SchemaColumn;
use crate::schema_graph::SchemaGraph;
use crate::schema_table::SchemaTable;

/// Emits runtime metadata for generic CRUD handlers.
///
/// The generated route table only knows paths; this artifact carries the column names, types,
/// primary key and encrypted flags so handlers can build SQL without introspecting the database
/// at runtime.
#[derive(Debug, Clone, Copy, Default)]
pub struct TablesEmitter;

impl TablesEmitter {
    /// Builds the emitter.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Renders `generated/tables.rs`.
    ///
    /// # Errors
    ///
    /// Returns an internal error if writing into the source buffer fails.
    pub fn emit(&self, graph: &SchemaGraph, header: &GeneratedHeader) -> Result<String, AppError> {
        let mut tables: Vec<&SchemaTable> = graph.tables().iter().collect();
        tables.sort_by(|left, right| left.name().cmp(right.name()));

        let mut source = String::new();
        writeln!(source, "{}", header.comment_line())
            .map_err(|error| AppError::Internal(error.to_string()))?;
        source.push_str("//! Generated table metadata for generic CRUD handlers.\n\n");
        source.push_str(
            "/// One generated column description.\n\
             pub struct GeneratedColumn {\n\
             \x20   /// Column name.\n\
             \x20   pub name: &'static str,\n\
             \x20   /// Type tag: uuid, text, integer, bigint, boolean, timestamptz, json, bytea.\n\
             \x20   pub type_tag: &'static str,\n\
             \x20   /// Ciphertext columns are output-only for filters/sorts.\n\
             \x20   pub encrypted: bool,\n\
             \x20   /// Primary key marker.\n\
             \x20   pub primary_key: bool,\n\
             \x20   /// Nullable marker.\n\
             \x20   pub nullable: bool,\n\
             }\n\n\
             /// One generated table description.\n\
             pub struct GeneratedTable {\n\
             \x20   /// SQL table name.\n\
             \x20   pub name: &'static str,\n\
             \x20   /// Primary key column name.\n\
             \x20   pub primary_key: &'static str,\n\
             \x20   /// Columns in declaration order.\n\
             \x20   pub columns: &'static [GeneratedColumn],\n\
             }\n\n",
        );

        source.push_str("/// Every generated table, in schema order.\n#[must_use]\n");
        source.push_str("pub fn tables() -> &'static [GeneratedTable] {\n    &[\n");
        for table in tables {
            let pk = table.primary_key().map_or("id", SchemaColumn::name);
            writeln!(
                source,
                "        GeneratedTable {{\n            name: \"{}\",\n            primary_key: \"{pk}\",\n            columns: &[",
                table.name()
            )
            .map_err(|error| AppError::Internal(error.to_string()))?;
            for column in table.columns() {
                writeln!(
                    source,
                    "                GeneratedColumn {{ name: \"{}\", type_tag: \"{}\", encrypted: {}, primary_key: {}, nullable: {} }},",
                    column.name(),
                    self.type_tag(column.column_type()),
                    column.is_encrypted(),
                    column.is_primary_key(),
                    column.is_nullable()
                )
                .map_err(|error| AppError::Internal(error.to_string()))?;
            }
            source.push_str("            ],\n        },\n");
        }
        source.push_str("    ]\n}\n");
        Ok(source)
    }

    fn type_tag(&self, column_type: ColumnType) -> &'static str {
        match column_type {
            ColumnType::Uuid => "uuid",
            ColumnType::Integer => "integer",
            ColumnType::BigInteger => "bigint",
            ColumnType::Boolean => "boolean",
            ColumnType::Timestamp => "timestamptz",
            ColumnType::Json => "json",
            ColumnType::Bytea => "bytea",
            ColumnType::Float => "float",
            ColumnType::Text => "text",
        }
    }
}
