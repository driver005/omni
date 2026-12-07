/// One embedded migration script.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Source {
    /// Version key, derived from the file name (`0001_control`).
    pub(crate) version: &'static str,
    /// Full script contents.
    pub(crate) sql: &'static str,
}
