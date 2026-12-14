//! `folder_moved_files`: `moved_files` asked of the folder's working copy.
//! No sibling test: it runs the real `Vcs`. The integration test `crates/tessera/tests/tools/tool_explore_revision_moved.rs`
//! proves it through explore; `moved_files_tests.rs` proves the rule it applies.

use crate::moved_files::moved_files;
use shared_git::default_vcs;
use shared_model::FileRecord;
use std::path::Path;

/// `moved_files` over the program's `Vcs` (`default_vcs`), so a caller with no dependency on it can ask.
pub fn folder_moved_files(root: &Path, recorded: &str, used: &[FileRecord]) -> Vec<String> {
    moved_files(&default_vcs(), root, recorded, used)
}
