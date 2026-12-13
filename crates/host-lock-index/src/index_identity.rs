//! The identity of a project's index.

/// The physical identity of an index: the `dev:ino` of its parent folder and database, and the database's
/// hard-link count. Readers may use an explicit database or the project's one in the process's own folder
/// (`CCTING_DIR`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexIdentity {
    pub dir_id: String,
    pub db_id: String,
    pub db_links: u64,
}
