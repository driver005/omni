use errors::AppError;
use proc_macro2::TokenStream;
use quote::quote;

use crate::generate_options::GenerateOptions;
use crate::rest::header::GeneratedHeader;
use crate::rest::naming::Naming;
use crate::rest::rust_source::RustSource;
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
    /// Returns an internal error if the generated tokens cannot be parsed back into Rust.
    pub fn emit(
        &self,
        graph: &SchemaGraph,
        _options: &GenerateOptions,
        header: &GeneratedHeader,
    ) -> Result<String, AppError> {
        let naming = Naming::new();
        let mut items = Vec::new();
        for table in graph.tables() {
            items.push(self.row_struct(table, &naming)?);
            items.push(self.payload_struct(
                table,
                &naming.create_type_name(table.name()),
                "create",
                true,
            )?);
            items.push(self.payload_struct(
                table,
                &naming.patch_type_name(table.name()),
                "patch",
                false,
            )?);
        }

        let mut source = RustSource::new().artifact(
            header,
            true,
            quote! {
                //! Generated DTOs. Encrypted columns are opaque strings and output-only;
                //! they never appear on create or patch payloads.

                use serde::{Deserialize, Serialize};

                #(#items)*
            },
        )?;

        let empty_payloads = graph
            .tables()
            .iter()
            .filter(|table| table.writable_columns().is_empty())
            .flat_map(|table| {
                [
                    naming.create_type_name(table.name()),
                    naming.patch_type_name(table.name()),
                ]
            })
            .collect::<Vec<_>>();
        self.mark_empty_payloads(&mut source, &empty_payloads);
        Ok(source)
    }

    /// Renders the row struct, including output-only encrypted columns.
    fn row_struct(&self, table: &SchemaTable, naming: &Naming) -> Result<TokenStream, AppError> {
        let ident = RustSource::new().ident(&naming.type_name(table.name()))?;
        let doc = format!(" Row of the `{}` table.", table.name());
        let fields = table
            .columns()
            .iter()
            .map(|column| self.field(column, false))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(quote! {
            #[doc = #doc]
            #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
            pub struct #ident {
                #(#fields),*
            }
        })
    }

    /// Renders a create or patch payload struct, excluding encrypted columns.
    fn payload_struct(
        &self,
        table: &SchemaTable,
        type_name: &str,
        verb: &str,
        require_non_nullable: bool,
    ) -> Result<TokenStream, AppError> {
        let ident = RustSource::new().ident(type_name)?;
        let doc = format!(
            " {verb} payload for `{}`. Encrypted and server-generated columns are omitted.",
            table.name()
        );
        let fields = table
            .writable_columns()
            .into_iter()
            .map(|column| {
                let optional = !require_non_nullable || column.is_nullable();
                self.field(column, optional)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(quote! {
            #[doc = #doc]
            #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
            pub struct #ident {
                #(#fields),*
            }
        })
    }

    /// Renders one struct field with a doc comment.
    fn field(&self, column: &SchemaColumn, force_optional: bool) -> Result<TokenStream, AppError> {
        let doc = if column.is_encrypted() {
            " Ciphertext. Output-only in filters and sort keys; accepted as ciphertext on writes."
        } else if column.is_primary_key() {
            " Primary key."
        } else {
            " Column value."
        };
        let rust_type = if column.is_encrypted() {
            "String".to_owned()
        } else if force_optional || column.is_nullable() {
            format!("Option<{}>", column.column_type().rust_type())
        } else {
            column.column_type().rust_type().to_owned()
        };
        let rust_type: syn::Type =
            syn::parse_str(&rust_type).map_err(|error| AppError::Internal(error.to_string()))?;
        let ident = RustSource::new().ident(column.name())?;
        Ok(quote! {
            #[doc = #doc]
            pub #ident: #rust_type
        })
    }

    /// Restores the `// no writable columns` marker that a syntax tree cannot carry.
    fn mark_empty_payloads(&self, source: &mut String, empty_payloads: &[String]) {
        for type_name in empty_payloads {
            let empty = format!("pub struct {type_name} {{}}");
            let marked = format!("pub struct {type_name} {{\n    // no writable columns\n}}");
            *source = source.replace(&empty, &marked);
        }
    }
}
