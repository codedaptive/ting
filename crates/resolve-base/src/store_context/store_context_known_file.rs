//! `StoreContext::known_file`: the fork's `knownFiles` answer in the resolver's `fileExists`
//! (src/resolution/index.ts:1017-1019).

use super::StoreContext;
use crate::disk_paths::is_known_path;

impl StoreContext<'_> {
    /// Whether `path` is an indexed file, from the files the context remembers (`MemoBounds::all_files`); `None`
    /// when it does not remember them. A list not yet held is read by `remembered_files` (its error kept); a list
    /// already held is not counted as a memo hit, because `file_exists` counts its hits through its own memo.
    pub(super) fn known_file(&self, path: &str) -> Option<bool> {
        let held = self.memo.lock().ok()?.files.as_ref().map(|files| is_known_path(&files.1, path));
        held.or_else(|| self.remembered_files("file_exists", |files| is_known_path(&files.1, path)))
    }
}
