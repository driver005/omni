/// CRUD operation selected for one generated route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrudOp {
    /// List rows.
    List,
    /// Read one row.
    Get,
    /// Insert one row.
    Create,
    /// Update one row.
    Patch,
    /// Delete one row.
    Delete,
}
