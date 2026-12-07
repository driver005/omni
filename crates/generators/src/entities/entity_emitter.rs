use std::fmt::Write;

use errors::AppError;

use crate::entities::naming::EntityNaming;
use crate::entities::type_mapper::EntityTypeMapper;
use crate::rest::header::GeneratedHeader;
use crate::schema_table::SchemaTable;

/// Emits one Rust source file per schema table, shaped as a sqlx row struct.
#[derive(Debug, Clone, Copy, Default)]
pub struct EntityEmitter;

impl EntityEmitter {
    /// Builds the emitter.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Renders the entity source for one table.
    ///
    /// # Errors
    ///
    /// Returns an internal error if writing into the source buffer fails.
    pub fn emit(&self, table: &SchemaTable, header: &GeneratedHeader) -> Result<String, AppError> {
        let naming = EntityNaming::new();
        let mapper = EntityTypeMapper::new();
        let type_name = naming.type_name(table.name());
        let mut source = String::new();
        writeln!(source, "{}", header.comment_line())
            .map_err(|error| AppError::Internal(error.to_string()))?;
        writeln!(source, "//! Row of the `{}` table.", table.name())
            .map_err(|error| AppError::Internal(error.to_string()))?;

        if table
            .columns()
            .iter()
            .any(|column| mapper.needs_utc_import(column))
        {
            source.push_str("\nuse chrono::Utc;\n");
        }

        writeln!(
            source,
            "\n/// Row of the `{}` table.\n\
             #[derive(Debug, Clone, serde::Serialize, serde::Deserialize, sqlx::FromRow)]\n\
             pub struct {type_name} {{",
            table.name()
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;

        for column in table.columns() {
            let doc = if mapper.is_ciphertext(column) {
                "Ciphertext; opaque."
            } else if column.is_primary_key() {
                "Primary key."
            } else {
                "Column value."
            };
            writeln!(
                source,
                "    /// {doc}\n    pub {}: {},",
                column.name(),
                mapper.field_type(column)
            )
            .map_err(|error| AppError::Internal(error.to_string()))?;
        }
        if table.columns().is_empty() {
            source.push_str("    // no columns\n");
        }

        source.push_str("}\n");
        Ok(source)
    }
}

#[cfg(test)]
mod tests {
    use super::EntityEmitter;
    use crate::column_type::ColumnType;
    use crate::rest::header::GeneratedHeader;
    use crate::schema_column::SchemaColumn;
    use crate::schema_table::SchemaTable;

    #[test]
    fn ciphertext_columns_are_opaque_strings_with_marker_doc() {
        let table = SchemaTable::new("messages").with_column(
            SchemaColumn::new("payload_ciphertext", ColumnType::Uuid)
                .with_encrypted(true)
                .with_nullable(true),
        );
        let source = EntityEmitter::new()
            .emit(&table, &GeneratedHeader::new("generator-entities", "cafe"))
            .expect("emission succeeds");
        assert!(source.contains("/// Ciphertext; opaque."));
        assert!(source.contains("pub payload_ciphertext: Option<String>"));
        assert!(!source.contains("uuid::Uuid"));
    }

    #[test]
    fn timestamp_columns_use_chrono_and_import_utc() {
        let table = SchemaTable::new("notes")
            .with_column(SchemaColumn::new("created_at", ColumnType::Timestamp));
        let source = EntityEmitter::new()
            .emit(&table, &GeneratedHeader::new("generator-entities", "cafe"))
            .expect("emission succeeds");
        assert!(source.contains("use chrono::Utc;"));
        assert!(source.contains("pub created_at: chrono::DateTime<Utc>"));
    }
}
