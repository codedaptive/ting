//! `folder_revision_moved`: `revision_moved` asked of the folder's working copy.
//! No sibling test: it runs the real `Vcs`. The integration test `crates/tessera/tests/tools/tool_explore_revision_moved.rs`
//! proves it through explore; `revision_moved_tests.rs` proves the rule it applies.

use crate::revision_move::RevisionMove;
use crate::revision_moved::revision_moved;
use shared_git::default_vcs;
use std::path::Path;
use graph_data::LayerState;

/// `revision_moved` over the program's `Vcs` (`default_vcs`), so a caller with no dependency on it can ask. A `root`
/// that does not exist (the folder itself is gone) is not moved, and the `Vcs` is not asked.
pub fn folder_revision_moved(root: &Path, states: &[LayerState]) -> Option<RevisionMove> {
    if !root.exists() {
        return None;
    }
    revision_moved(&default_vcs(), root, states)
}
