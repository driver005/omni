use errors::AppError;
use quote::quote;

use crate::column_type::ColumnType;
use crate::rest::header::GeneratedHeader;
use crate::rest::rust_source::RustSource;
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
    /// Returns an internal error if the generated tokens cannot be parsed back into Rust.
    pub fn emit(&self, graph: &SchemaGraph, header: &GeneratedHeader) -> Result<String, AppError> {
        let mut tables: Vec<&SchemaTable> = graph.tables().iter().collect();
        tables.sort_by(|left, right| left.name().cmp(right.name()));

        let entries = tables
            .iter()
            .map(|table| {
                let name = table.name();
                let primary_key = table.primary_key().map_or("id", SchemaColumn::name);
                let columns = table
                    .columns()
                    .iter()
                    .map(|column| {
                        let name = column.name();
                        let type_tag = self.type_tag(column.column_type());
                        let encrypted = column.is_encrypted();
                        let primary_key = column.is_primary_key();
                        let nullable = column.is_nullable();
                        quote! {
                            GeneratedColumn {
                                name: #name,
                                type_tag: #type_tag,
                                encrypted: #encrypted,
                                primary_key: #primary_key,
                                nullable: #nullable,
                            }
                        }
                    })
                    .collect::<Vec<_>>();
                quote! {
                    GeneratedTable {
                        name: #name,
                        primary_key: #primary_key,
                        columns: &[#(#columns),*],
                    }
                }
            })
            .collect::<Vec<_>>();

        RustSource::new().artifact(
            header,
            false,
            quote! {
                //! Generated table metadata for generic CRUD handlers.

                /// One generated column description.
                pub struct GeneratedColumn {
                    /// Column name.
                    pub name: &'static str,
                    /// Type tag: uuid, text, integer, bigint, boolean, timestamptz, json, bytea.
                    pub type_tag: &'static str,
                    /// Ciphertext columns are output-only for filters/sorts.
                    pub encrypted: bool,
                    /// Primary key marker.
                    pub primary_key: bool,
                    /// Nullable marker.
                    pub nullable: bool,
                }

                /// One generated table description.
                pub struct GeneratedTable {
                    /// SQL table name.
                    pub name: &'static str,
                    /// Primary key column name.
                    pub primary_key: &'static str,
                    /// Columns in declaration order.
                    pub columns: &'static [GeneratedColumn],
                }

                /// Every generated table, in schema order.
                #[must_use]
                pub fn tables() -> &'static [GeneratedTable] {
                    &[#(#entries),*]
                }
            },
        )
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
