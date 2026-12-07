//! Shared rendering for generated Rust artifacts.
//!
//! Emitters build `quote!` token streams; this type parses them into a [`syn::File`] and lets
//! `prettyplease` produce the final source, so generated code never goes through string
//! concatenation.

use errors::AppError;
use proc_macro2::TokenStream;

use crate::rest::header::GeneratedHeader;

/// Formats syntax trees as generated Rust with the ownership header on top.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct RustSource;

impl RustSource {
    /// Builds the renderer.
    pub(crate) fn new() -> Self {
        Self
    }

    /// Renders one artifact: the ownership header, then the formatted syntax tree.
    ///
    /// `separate` inserts a blank line between the header and the module docs, matching the
    /// layout of the emitters that predate this renderer.
    ///
    /// # Errors
    ///
    /// Returns an internal error if the token stream is not a valid Rust file.
    pub(crate) fn artifact(
        &self,
        header: &GeneratedHeader,
        separate: bool,
        tokens: TokenStream,
    ) -> Result<String, AppError> {
        let file: syn::File =
            syn::parse2(tokens).map_err(|error| AppError::Internal(error.to_string()))?;
        let gap = if separate { "\n\n" } else { "\n" };
        Ok(format!(
            "{}{gap}{}",
            header.comment_line(),
            prettyplease::unparse(&file)
        ))
    }

    /// Parses one generated identifier, rejecting names that cannot be Rust idents.
    ///
    /// # Errors
    ///
    /// Returns an internal error when the schema name is not a valid identifier.
    pub(crate) fn ident(&self, name: &str) -> Result<syn::Ident, AppError> {
        syn::parse_str(name).map_err(|error| AppError::Internal(error.to_string()))
    }
}
