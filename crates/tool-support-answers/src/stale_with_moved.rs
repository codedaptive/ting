//! `stale_with_moved`: an answer's stale files, then the used files that differ since the revision the index records.
//! No sibling test: it runs the real `Vcs` (`folder_moved_files`). The integration tests
//! `crates/tessera/tests/tools/tool_explore_revision_moved.rs` and `tool_source_branch_switch.rs` prove it through
//! explore, symbol and node.

use shared_model::FileRecord;
use std::path::Path;

use tool_support_revision::{folder_moved_files, RevisionMove};

/// `stale` followed by the used files that differ from the revision `moved` records (`folder_moved_files`) and are
/// not in `stale` already; `stale` as it is when `moved` is `None` or nothing was used, and then the `Vcs` is not
/// asked (SPEC-codegraph-server rule 55).
pub fn stale_with_moved(
    root: &Path,
    mut stale: Vec<String>,
    moved: Option<&RevisionMove>,
    used: &[FileRecord],
) -> Vec<String> {
    if let Some(moved) = moved.filter(|_| !used.is_empty()) {
        for path in folder_moved_files(root, &moved.recorded, used) {
            if !stale.contains(&path) {
                stale.push(path);
            }
        }
    }
    stale
}
