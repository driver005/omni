use crate::column_type::ColumnType;
use crate::schema_column::SchemaColumn;

/// Maps schema columns onto the Rust types used by generated sqlx entity structs.
///
/// Mapping is intentionally explicit and separate from [`ColumnType::rust_type`]: entity
/// structs use precise types (`uuid::Uuid`, `i32`, `chrono::DateTime<Utc>`) while the REST
/// DTO surface keeps string identifiers for transport compatibility.
#[derive(Debug, Clone, Copy, Default)]
pub struct EntityTypeMapper;

impl EntityTypeMapper {
    /// Builds the mapper.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Whether a column holds ciphertext, either flagged or by the `*_ciphertext` convention.
    #[must_use]
    pub fn is_ciphertext(&self, column: &SchemaColumn) -> bool {
        if column.is_encrypted() {
            return true;
        }
        let name = column.name().to_ascii_lowercase();
        name == "ciphertext" || name.ends_with("_ciphertext")
    }

    /// Non-optional Rust type for a column.
    ///
    /// Ciphertext always renders as `String`, whatever its declared SQL type.
    #[must_use]
    pub fn rust_type(&self, column: &SchemaColumn) -> &'static str {
        if self.is_ciphertext(column) {
            return "String";
        }
        match column.column_type() {
            ColumnType::Uuid => "uuid::Uuid",
            ColumnType::Text => "String",
            ColumnType::Integer => "i32",
            ColumnType::BigInteger => "i64",
            ColumnType::Float => "f64",
            ColumnType::Boolean => "bool",
            ColumnType::Timestamp => "chrono::DateTime<Utc>",
            ColumnType::Json => "serde_json::Value",
            ColumnType::Bytea => "Vec<u8>",
        }
    }

    /// Rust type for a field, wrapping nullable columns in `Option<T>`.
    #[must_use]
    pub fn field_type(&self, column: &SchemaColumn) -> String {
        let rust_type = self.rust_type(column);
        if column.is_nullable() {
            format!("Option<{rust_type}>")
        } else {
            rust_type.to_owned()
        }
    }

    /// Whether the column needs the `chrono::Utc` import in the emitted file.
    #[must_use]
    pub fn needs_utc_import(&self, column: &SchemaColumn) -> bool {
        !self.is_ciphertext(column) && matches!(column.column_type(), ColumnType::Timestamp)
    }
}

#[cfg(test)]
mod tests {
    use super::EntityTypeMapper;
    use crate::column_type::ColumnType;
    use crate::schema_column::SchemaColumn;

    #[test]
    fn maps_every_schema_type() {
        let mapper = EntityTypeMapper::new();
        let cases = [
            (ColumnType::Uuid, "uuid::Uuid"),
            (ColumnType::Text, "String"),
            (ColumnType::Integer, "i32"),
            (ColumnType::BigInteger, "i64"),
            (ColumnType::Float, "f64"),
            (ColumnType::Boolean, "bool"),
            (ColumnType::Timestamp, "chrono::DateTime<Utc>"),
            (ColumnType::Json, "serde_json::Value"),
            (ColumnType::Bytea, "Vec<u8>"),
        ];
        for (column_type, expected) in cases {
            let column = SchemaColumn::new("value", column_type);
            assert_eq!(mapper.rust_type(&column), expected);
        }
    }
}
