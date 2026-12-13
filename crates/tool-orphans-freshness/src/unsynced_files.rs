//! `unsynced_files`: the changed files the index does not describe, by their content hashes.

use super::is_inside_root;
use ::tool_support::queries_shared::{ChangeStatus, ChangedFile};

/// The rule of the fork's `checkIndexCurrency`, over three lookups by project-relative path: `stored_hash` (the
/// index's hash, `None` with no file record), `present` (on disk; a followed symlink counts, a dangling one does not)
/// and `disk_hash` (the hash the index would store for the file now, `None` when it cannot be read). A file is
/// listed when it is not deleted, is inside the root, has a stored hash, is present, is readable, and its two hashes
/// differ. Listed in diff order.
pub fn unsynced_files(
    files: &[ChangedFile],
    stored_hash: &dyn Fn(&str) -> Option<String>,
    present: &dyn Fn(&str) -> bool,
    disk_hash: &dyn Fn(&str) -> Option<String>,
) -> Vec<String> {
    files
        .iter()
        .filter(|f| f.status != ChangeStatus::Deleted && is_inside_root(&f.path))
        .filter(|f| {
            stored_hash(&f.path)
                .is_some_and(|stored| present(&f.path) && disk_hash(&f.path).is_some_and(|disk| disk != stored))
        })
        .map(|f| f.path.clone())
        .collect()
}
