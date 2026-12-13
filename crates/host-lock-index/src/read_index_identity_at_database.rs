//! Reading the physical identity of one selected database.

use super::IndexIdentity;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Stats the exact database and its parent, without choosing a location or probing its schema.
/// The database identity and link count come from the same stat; missing metadata yields no identity.
#[cfg(unix)]
pub fn read_index_identity_at_database(db_path: &Path) -> Option<IndexIdentity> {
    let dir = std::fs::metadata(db_path.parent()?).ok()?;
    let db = std::fs::metadata(db_path).ok()?;
    Some(IndexIdentity {
        dir_id: format!("{}:{}", dir.dev(), dir.ino()),
        db_id: format!("{}:{}", db.dev(), db.ino()),
        db_links: db.nlink(),
    })
}

/// No identity off unix: there is no `dev:ino` to read, as the fork's `readIndexIdentity` on win32.
#[cfg(not(unix))]
pub fn read_index_identity_at_database(_db_path: &Path) -> Option<IndexIdentity> {
    None
}
