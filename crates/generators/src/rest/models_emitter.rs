use std::fmt::Write;

use errors::AppError;

use crate::generate_options::GenerateOptions;
use crate::rest::header::GeneratedHeader;
use crate::rest::naming::Naming;
use crate::schema_column::SchemaColumn;
use crate::schema_graph::SchemaGraph;
use crate::schema_table::SchemaTable;

/// Emits `generated/models.rs`: one Rust struct per table plus create/patch payloads.
///
/// Encrypted columns render as `String` and appear only on the row struct.
#[derive(Debug, Clone, Copy, Default)]
pub struct ModelsEmitter;

impl ModelsEmitter {
    /// Builds the emitter.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Renders the model source.
    ///
    /// # Errors
    ///
    /// Returns an internal error if writing into the source buffer fails.
    pub fn emit(
        &self,
        graph: &SchemaGraph,
        _options: &GenerateOptions,
        header: &GeneratedHeader,
    ) -> Result<String, AppError> {
        let naming = Naming::new();
        let mut source = String::new();
        writeln!(source, "{}", header.comment_line())
            .map_err(|error| AppError::Internal(error.to_string()))?;
        source.push_str(
            "\n//! Generated DTOs. Encrypted columns are opaque strings and output-only;\n\
             //! they never appear on create or patch payloads.\n\n\
             use serde::{Deserialize, Serialize};\n",
        );

        for table in graph.tables() {
            self.write_row_struct(&mut source, table, &naming)?;
            self.write_payload_struct(
                &mut source,
                table,
                &naming.create_type_name(table.name()),
                "create",
                true,
            )?;
            self.write_payload_struct(
                &mut source,
                table,
                &naming.patch_type_name(table.name()),
                "patch",
                false,
            )?;
        }

        Ok(source)
    }

    /// Writes the row struct, including output-only encrypted columns.
    fn write_row_struct(
        &self,
        source: &mut String,
        table: &SchemaTable,
        naming: &Naming,
    ) -> Result<(), AppError> {
        let type_name = naming.type_name(table.name());
        writeln!(source, "\n/// Row of the `{}` table.", table.name())
            .map_err(|error| AppError::Internal(error.to_string()))?;
        writeln!(
            source,
            "#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\npub struct {type_name} {{"
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;
        for column in table.columns() {
            self.write_field(source, column, false)?;
        }
        source.push_str("}\n");
        Ok(())
    }

    /// Writes a create or patch payload struct, excluding encrypted columns.
    fn write_payload_struct(
        &self,
        source: &mut String,
        table: &SchemaTable,
        type_name: &str,
        verb: &str,
        require_non_nullable: bool,
    ) -> Result<(), AppError> {
        writeln!(
            source,
            "\n/// {verb} payload for `{}`. Encrypted and server-generated columns are omitted.",
            table.name()
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;
        writeln!(
            source,
            "#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]\npub struct {type_name} {{"
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;
        let columns = table.writable_columns();
        if columns.is_empty() {
            source.push_str("    // no writable columns\n");
        }
        for column in columns {
            let optional = !require_non_nullable || column.is_nullable();
            self.write_field(source, column, optional)?;
        }
        source.push_str("}\n");
        Ok(())
    }

    /// Writes one struct field with a doc comment.
    fn write_field(
        &self,
        source: &mut String,
        column: &SchemaColumn,
        force_optional: bool,
    ) -> Result<(), AppError> {
        let doc = if column.is_encrypted() {
            "Ciphertext. Output-only in filters and sort keys; accepted as ciphertext on writes."
        } else if column.is_primary_key() {
            "Primary key."
        } else {
            "Column value."
        };
        let rust_type = if column.is_encrypted() {
            "String".to_owned()
        } else if force_optional || column.is_nullable() {
            format!("Option<{}>", column.column_type().rust_type())
        } else {
            column.column_type().rust_type().to_owned()
        };
        writeln!(
            source,
            "    /// {doc}\n    pub {}: {rust_type},",
            column.name()
        )
        .map_err(|error| AppError::Internal(error.to_string()))
    }
}
