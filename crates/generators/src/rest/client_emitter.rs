use std::fmt::Write;

use errors::AppError;

use crate::generate_options::GenerateOptions;
use crate::rest::header::GeneratedHeader;
use crate::rest::naming::Naming;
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
    /// Returns an internal error if writing into the source buffer fails.
    pub fn emit(
        &self,
        graph: &SchemaGraph,
        options: &GenerateOptions,
        header: &GeneratedHeader,
    ) -> Result<String, AppError> {
        let naming = Naming::new();
        let mut source = String::new();
        writeln!(source, "{}", header.comment_line())
            .map_err(|error| AppError::Internal(error.to_string()))?;
        source.push_str(PREAMBLE);

        source.push_str("/// Generated client for the REST surface.\n\
             pub struct WorkerClient<T> {\n    transport: T,\n}\n\n\
             impl<T: Transport> WorkerClient<T> {\n\
             \x20   /// Wraps a transport implementation.\n\
             \x20   #[must_use]\n\
             \x20   pub fn new(transport: T) -> Self { Self { transport } }\n\n\
             \x20   /// Sends a request and returns the raw response body on a 2xx status.\n\
             \x20   async fn send_text(&self, request: TransportRequest) -> Result<String, TransportError> {\n\
             \x20       let response = self.transport.send(request).await?;\n\
             \x20       if (200..300).contains(&response.status()) {\n\
             \x20           Ok(response.body().to_owned())\n\
             \x20       } else {\n\
             \x20           Err(TransportError::new(format!(\"unexpected status {}\", response.status())))\n\
             \x20       }\n\
             \x20   }\n");

        for table in graph.tables() {
            self.write_table_methods(&mut source, table, options, &naming)?;
        }

        source.push_str("}\n");
        Ok(source)
    }

    /// Writes list/create/get/patch/delete/claim/result for one table.
    fn write_table_methods(
        &self,
        source: &mut String,
        table: &SchemaTable,
        options: &GenerateOptions,
        naming: &Naming,
    ) -> Result<(), AppError> {
        let collection_path = options.route_path(table.name());
        let row_type = naming.type_name(table.name());
        let create_type = naming.create_type_name(table.name());
        let patch_type = naming.patch_type_name(table.name());

        let list_method = naming.method("list", table.name());
        writeln!(
            source,
            "\n    /// Lists `{}` rows.\n    \
             pub async fn {list_method}(\n        &self,\n        limit: Option<u32>,\n        offset: Option<u64>,\n    ) -> Result<String, TransportError> {{\n        \
             let mut query = Vec::new();\n        \
             if let Some(value) = limit {{\n            query.push((\"limit\".to_owned(), value.to_string()));\n        }}\n        \
             if let Some(value) = offset {{\n            query.push((\"offset\".to_owned(), value.to_string()));\n        }}\n        \
             let request = TransportRequest::new(\"GET\", \"{collection_path}\").with_query(query);\n        \
             self.send_text(request).await\n    }}\n",
            table.name()
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;

        let create_method = naming.method("create", table.name());
        writeln!(
            source,
            "\n    /// Creates a `{}` row.\n    \
             pub async fn {create_method}(\n        &self,\n        body: &{create_type},\n    ) -> Result<String, TransportError> {{\n        \
             let payload = serde_json::to_string(body)\n            .map_err(|error| TransportError::new(error.to_string()))?;\n        \
             let request = TransportRequest::new(\"POST\", \"{collection_path}\").with_body(payload);\n        \
             self.send_text(request).await\n    }}\n",
            table.name()
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;

        let get_method = naming.item_method("get", table.name());
        writeln!(
            source,
            "\n    /// Fetches one `{row_type}` row by id.\n    \
             pub async fn {get_method}(&self, id: &str) -> Result<String, TransportError> {{\n        \
             let request = TransportRequest::new(\"GET\", format!(\"{collection_path}/{{}}\", id));\n        \
             self.send_text(request).await\n    }}\n"
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;

        let patch_method = naming.item_method("patch", table.name());
        writeln!(
            source,
            "\n    /// Patches one `{row_type}` row by id.\n    \
             pub async fn {patch_method}(\n        &self,\n        id: &str,\n        body: &{patch_type},\n    ) -> Result<String, TransportError> {{\n        \
             let payload = serde_json::to_string(body)\n            .map_err(|error| TransportError::new(error.to_string()))?;\n        \
             let request = TransportRequest::new(\"PATCH\", format!(\"{collection_path}/{{}}\", id)).with_body(payload);\n        \
             self.send_text(request).await\n    }}\n"
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;

        let delete_method = naming.item_method("delete", table.name());
        writeln!(
            source,
            "\n    /// Deletes one `{row_type}` row by id.\n    \
             pub async fn {delete_method}(&self, id: &str) -> Result<String, TransportError> {{\n        \
             let request = TransportRequest::new(\"DELETE\", format!(\"{collection_path}/{{}}\", id));\n        \
             self.send_text(request).await\n    }}\n"
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;

        let claim_method = naming.item_method("claim", table.name());
        writeln!(
            source,
            "\n    /// Claims one `{row_type}` row; body carries the claim request.\n    \
             pub async fn {claim_method}(\n        &self,\n        id: &str,\n        body: &serde_json::Value,\n    ) -> Result<String, TransportError> {{\n        \
             let payload = serde_json::to_string(body)\n            .map_err(|error| TransportError::new(error.to_string()))?;\n        \
             let request = TransportRequest::new(\"POST\", format!(\"{collection_path}/{{}}/claim\", id))\n            .with_body(payload);\n        \
             self.send_text(request).await\n    }}\n"
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;

        let result_method = naming.item_method("result", table.name());
        writeln!(
            source,
            "\n    /// Submits the result for one `{row_type}` row.\n    \
             pub async fn {result_method}(\n        &self,\n        id: &str,\n        body: &serde_json::Value,\n    ) -> Result<String, TransportError> {{\n        \
             let payload = serde_json::to_string(body)\n            .map_err(|error| TransportError::new(error.to_string()))?;\n        \
             let request = TransportRequest::new(\"POST\", format!(\"{collection_path}/{{}}/result\", id))\n            .with_body(payload);\n        \
             self.send_text(request).await\n    }}\n"
        )
        .map_err(|error| AppError::Internal(error.to_string()))?;

        Ok(())
    }
}

/// Fixed types shared by every generated client.
const PREAMBLE: &str = "\n//! Generated worker client. Framework-agnostic: implement `Transport` for your stack.\n\
//!\n\
//! Mount this file next to `models.rs` so `use super::models::*;` resolves.\n\n\
use super::models::*;\n\n\
/// One transport-agnostic request.\n\
#[derive(Debug, Clone, PartialEq, Eq)]\n\
pub struct TransportRequest {\n\
\x20   method: &'static str,\n\
\x20   path: String,\n\
\x20   query: Vec<(String, String)>,\n\
\x20   body: Option<String>,\n\
}\n\n\
impl TransportRequest {\n\
\x20   /// Builds a request for a method and path.\n\
\x20   #[must_use]\n\
\x20   pub fn new(method: &'static str, path: impl Into<String>) -> Self {\n\
\x20       Self { method, path: path.into(), query: Vec::new(), body: None }\n\
\x20   }\n\n\
\x20   /// Attaches query parameters.\n\
\x20   #[must_use]\n\
\x20   pub fn with_query(mut self, query: Vec<(String, String)>) -> Self {\n\
\x20       self.query = query;\n\
\x20       self\n\
\x20   }\n\n\
\x20   /// Attaches a JSON body.\n\
\x20   #[must_use]\n\
\x20   pub fn with_body(mut self, body: impl Into<String>) -> Self {\n\
\x20       self.body = Some(body.into());\n\
\x20       self\n\
\x20   }\n\n\
\x20   /// HTTP method.\n\
\x20   #[must_use]\n\
\x20   pub fn method(&self) -> &'static str { self.method }\n\n\
\x20   /// Request path, including the versioned base.\n\
\x20   #[must_use]\n\
\x20   pub fn path(&self) -> &str { &self.path }\n\n\
\x20   /// Query parameters in insertion order.\n\
\x20   #[must_use]\n\
\x20   pub fn query(&self) -> &[(String, String)] { &self.query }\n\n\
\x20   /// JSON body, when present.\n\
\x20   #[must_use]\n\
\x20   pub fn body(&self) -> Option<&str> { self.body.as_deref() }\n\
}\n\n\
/// Raw transport response.\n\
#[derive(Debug, Clone, PartialEq, Eq)]\n\
pub struct TransportResponse {\n\
\x20   status: u16,\n\
\x20   body: String,\n\
}\n\n\
impl TransportResponse {\n\
\x20   /// Builds a response from a status code and body.\n\
\x20   #[must_use]\n\
\x20   pub fn new(status: u16, body: impl Into<String>) -> Self {\n\
\x20       Self { status, body: body.into() }\n\
\x20   }\n\n\
\x20   /// HTTP status code.\n\
\x20   #[must_use]\n\
\x20   pub fn status(&self) -> u16 { self.status }\n\n\
\x20   /// Response body.\n\
\x20   #[must_use]\n\
\x20   pub fn body(&self) -> &str { &self.body }\n\n\
\x20   /// Whether the status is 2xx.\n\
\x20   #[must_use]\n\
\x20   pub fn is_success(&self) -> bool { (200..300).contains(&self.status) }\n\
}\n\n\
/// Transport failure.\n\
#[derive(Debug, Clone, PartialEq, Eq)]\n\
pub struct TransportError {\n\
\x20   message: String,\n\
}\n\n\
impl TransportError {\n\
\x20   /// Builds an error from a message.\n\
\x20   #[must_use]\n\
\x20   pub fn new(message: impl Into<String>) -> Self { Self { message: message.into() } }\n\n\
\x20   /// Error message.\n\
\x20   #[must_use]\n\
\x20   pub fn message(&self) -> &str { &self.message }\n\
}\n\n\
impl std::fmt::Display for TransportError {\n\
\x20   fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {\n\
\x20       formatter.write_str(&self.message)\n\
\x20   }\n\
}\n\n\
impl std::error::Error for TransportError {}\n\n\
/// The HTTP stack a worker plugs in.\n\
pub trait Transport {\n\
\x20   /// Sends one request and resolves with the raw response.\n\
\x20   fn send(\n\
\x20       &self,\n\
\x20       request: TransportRequest,\n\
\x20   ) -> impl std::future::Future<Output = Result<TransportResponse, TransportError>> + Send;\n\
}\n\n";
