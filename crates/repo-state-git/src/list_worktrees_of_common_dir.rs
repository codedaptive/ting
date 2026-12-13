//! Verify a store before reading the worktree roots used by teardown.
use ccvcslib::Vcs;
use std::path::{Path, PathBuf};
use vcs_worktree::is_common_store;

/// Preserve the listed spellings for directory identity checks. Return none if either read fails
/// or the directory actually belongs to a different store.
pub fn list_worktrees_of_common_dir(vcs: &dyn Vcs, common_dir: &Path) -> Option<Vec<PathBuf>> {
    if !is_common_store(vcs, common_dir) {
        return None;
    }
    vcs.sibling_working_copies(common_dir).ok().map(|copies| copies.into_iter().map(|copy| copy.root).collect())
}
