/// How one credential value is parsed and validated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialKind {
    /// Free-form text, stored verbatim.
    Text,
    /// Absolute HTTP endpoint; trailing slashes are trimmed and the scheme is validated.
    Url,
    /// Boolean flag parsed from the accepted textual forms.
    Flag,
}
