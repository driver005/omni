use errors::AppError;
use proc_macro2::TokenStream;
use quote::quote;

use crate::generate_options::GenerateOptions;
use crate::rest::header::GeneratedHeader;
use crate::rest::naming::Naming;
use crate::rest::rust_source::RustSource;
use crate::schema_graph::SchemaGraph;
use crate::schema_table::SchemaTable;

/// Emits `generated/worker_client.rs`: one typed client method set per table over a
/// framework-agnostic [`Transport`] trait.
///
/// The generated client never references an HTTP crate; callers implement `Transport` for
/// whatever stack the worker uses.
#[derive(Debug, Clone, Copy, Default)]
pub struct ClientEmitter;

impl ClientEmitter {
    /// Builds the emitter.
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    /// Renders the worker client source.
    ///
    /// # Errors
    ///
    /// Returns an internal error if the generated tokens cannot be parsed back into Rust.
    pub fn emit(
        &self,
        graph: &SchemaGraph,
        options: &GenerateOptions,
        header: &GeneratedHeader,
    ) -> Result<String, AppError> {
        let naming = Naming::new();
        let methods = graph
            .tables()
            .iter()
            .map(|table| self.table_methods(table, options, &naming))
            .collect::<Result<Vec<_>, _>>()?;

        RustSource::new().artifact(
            header,
            true,
            quote! {
                //! Generated worker client. Framework-agnostic: implement `Transport` for your stack.
                //!
                //! Mount this file next to `models.rs` so `use super::models::*;` resolves.

                use super::models::*;

                /// One transport-agnostic request.
                #[derive(Debug, Clone, PartialEq, Eq)]
                pub struct TransportRequest {
                    method: &'static str,
                    path: String,
                    query: Vec<(String, String)>,
                    body: Option<String>,
                }

                impl TransportRequest {
                    /// Builds a request for a method and path.
                    #[must_use]
                    pub fn new(method: &'static str, path: impl Into<String>) -> Self {
                        Self { method, path: path.into(), query: Vec::new(), body: None }
                    }

                    /// Attaches query parameters.
                    #[must_use]
                    pub fn with_query(mut self, query: Vec<(String, String)>) -> Self {
                        self.query = query;
                        self
                    }

                    /// Attaches a JSON body.
                    #[must_use]
                    pub fn with_body(mut self, body: impl Into<String>) -> Self {
                        self.body = Some(body.into());
                        self
                    }

                    /// HTTP method.
                    #[must_use]
                    pub fn method(&self) -> &'static str { self.method }

                    /// Request path, including the versioned base.
                    #[must_use]
                    pub fn path(&self) -> &str { &self.path }

                    /// Query parameters in insertion order.
                    #[must_use]
                    pub fn query(&self) -> &[(String, String)] { &self.query }

                    /// JSON body, when present.
                    #[must_use]
                    pub fn body(&self) -> Option<&str> { self.body.as_deref() }
                }

                /// Raw transport response.
                #[derive(Debug, Clone, PartialEq, Eq)]
                pub struct TransportResponse {
                    status: u16,
                    body: String,
                }

                impl TransportResponse {
                    /// Builds a response from a status code and body.
                    #[must_use]
                    pub fn new(status: u16, body: impl Into<String>) -> Self {
                        Self { status, body: body.into() }
                    }

                    /// HTTP status code.
                    #[must_use]
                    pub fn status(&self) -> u16 { self.status }

                    /// Response body.
                    #[must_use]
                    pub fn body(&self) -> &str { &self.body }

                    /// Whether the status is 2xx.
                    #[must_use]
                    pub fn is_success(&self) -> bool { (200..300).contains(&self.status) }
                }

                /// Transport failure.
                #[derive(Debug, Clone, PartialEq, Eq)]
                pub struct TransportError {
                    message: String,
                }

                impl TransportError {
                    /// Builds an error from a message.
                    #[must_use]
                    pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } }

                    /// Error message.
                    #[must_use]
                    pub fn message(&self) -> &str { &self.message }
                }

                impl std::fmt::Display for TransportError {
                    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        formatter.write_str(&self.message)
                    }
                }

                impl std::error::Error for TransportError {}

                /// The HTTP stack a worker plugs in.
                pub trait Transport {
                    /// Sends one request and resolves with the raw response.
                    fn send(
                        &self,
                        request: TransportRequest,
                    ) -> impl std::future::Future<Output = Result<TransportResponse, TransportError>> + Send;
                }

                /// Generated client for the REST surface.
                pub struct WorkerClient<T> {
                    transport: T,
                }

                impl<T: Transport> WorkerClient<T> {
                    /// Wraps a transport implementation.
                    #[must_use]
                    pub fn new(transport: T) -> Self { Self { transport } }

                    /// Sends a request and returns the raw response body on a 2xx status.
                    async fn send_text(&self, request: TransportRequest) -> Result<String, TransportError> {
                        let response = self.transport.send(request).await?;
                        if (200..300).contains(&response.status()) {
                            Ok(response.body().to_owned())
                        } else {
                            Err(TransportError::new(format!("unexpected status {}", response.status())))
                        }
                    }

                    #(#methods)*
                }
            },
        )
    }

    /// Writes list/create/get/patch/delete/claim/result for one table.
    fn table_methods(
        &self,
        table: &SchemaTable,
        options: &GenerateOptions,
        naming: &Naming,
    ) -> Result<TokenStream, AppError> {
        let source = RustSource::new();
        let collection_path = options.route_path(table.name());
        let item_format = format!("{collection_path}/{{}}");
        let claim_format = format!("{collection_path}/{{}}/claim");
        let result_format = format!("{collection_path}/{{}}/result");
        let row_type = naming.type_name(table.name());
        let create_type = source.ident(&naming.create_type_name(table.name()))?;
        let patch_type = source.ident(&naming.patch_type_name(table.name()))?;

        let list_method = source.ident(&naming.method("list", table.name()))?;
        let list_doc = format!(" Lists `{}` rows.", table.name());
        let create_method = source.ident(&naming.method("create", table.name()))?;
        let create_doc = format!(" Creates a `{}` row.", table.name());
        let get_method = source.ident(&naming.item_method("get", table.name()))?;
        let get_doc = format!(" Fetches one `{row_type}` row by id.");
        let patch_method = source.ident(&naming.item_method("patch", table.name()))?;
        let patch_doc = format!(" Patches one `{row_type}` row by id.");
        let delete_method = source.ident(&naming.item_method("delete", table.name()))?;
        let delete_doc = format!(" Deletes one `{row_type}` row by id.");
        let claim_method = source.ident(&naming.item_method("claim", table.name()))?;
        let claim_doc = format!(" Claims one `{row_type}` row; body carries the claim request.");
        let result_method = source.ident(&naming.item_method("result", table.name()))?;
        let result_doc = format!(" Submits the result for one `{row_type}` row.");

        Ok(quote! {
            #[doc = #list_doc]
            pub async fn #list_method(
                &self,
                limit: Option<u32>,
                offset: Option<u64>,
            ) -> Result<String, TransportError> {
                let mut query = Vec::new();
                if let Some(value) = limit {
                    query.push(("limit".to_owned(), value.to_string()));
                }
                if let Some(value) = offset {
                    query.push(("offset".to_owned(), value.to_string()));
                }
                let request = TransportRequest::new("GET", #collection_path).with_query(query);
                self.send_text(request).await
            }

            #[doc = #create_doc]
            pub async fn #create_method(
                &self,
                body: & #create_type,
            ) -> Result<String, TransportError> {
                let payload = serde_json::to_string(body)
                    .map_err(|error| TransportError::new(error.to_string()))?;
                let request = TransportRequest::new("POST", #collection_path).with_body(payload);
                self.send_text(request).await
            }

            #[doc = #get_doc]
            pub async fn #get_method(&self, id: &str) -> Result<String, TransportError> {
                let request = TransportRequest::new("GET", format!(#item_format, id));
                self.send_text(request).await
            }

            #[doc = #patch_doc]
            pub async fn #patch_method(
                &self,
                id: &str,
                body: & #patch_type,
            ) -> Result<String, TransportError> {
                let payload = serde_json::to_string(body)
                    .map_err(|error| TransportError::new(error.to_string()))?;
                let request = TransportRequest::new("PATCH", format!(#item_format, id)).with_body(payload);
                self.send_text(request).await
            }

            #[doc = #delete_doc]
            pub async fn #delete_method(&self, id: &str) -> Result<String, TransportError> {
                let request = TransportRequest::new("DELETE", format!(#item_format, id));
                self.send_text(request).await
            }

            #[doc = #claim_doc]
            pub async fn #claim_method(
                &self,
                id: &str,
                body: &serde_json::Value,
            ) -> Result<String, TransportError> {
                let payload = serde_json::to_string(body)
                    .map_err(|error| TransportError::new(error.to_string()))?;
                let request = TransportRequest::new("POST", format!(#claim_format, id))
                    .with_body(payload);
                self.send_text(request).await
            }

            #[doc = #result_doc]
            pub async fn #result_method(
                &self,
                id: &str,
                body: &serde_json::Value,
            ) -> Result<String, TransportError> {
                let payload = serde_json::to_string(body)
                    .map_err(|error| TransportError::new(error.to_string()))?;
                let request = TransportRequest::new("POST", format!(#result_format, id))
                    .with_body(payload);
                self.send_text(request).await
            }
        })
    }
}
