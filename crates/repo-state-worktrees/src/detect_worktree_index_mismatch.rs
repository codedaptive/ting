//! `detect_worktree_index_mismatch`: a worktree that borrowed another worktree's index.

use std::path::Path;

use super::same_directory::same_directory;
use super::{git_common_dir, git_worktree_root, WorktreeIndexMismatch};
use ::shared_paths::canonical_path;
use crate::Vcs;

/// The fork's `detectWorktreeIndexMismatch`: `start_path` lives in one git working tree but the index it resolved
/// (`index_root`) belongs to a different one, so answers reflect that tree's code (often another branch).
///
/// `None`, nothing to warn about, when `start_path` is not in a repository; when the index is in `start_path`'s own
/// working tree; when `index_root` is not itself a working-tree root (a plain ancestor that holds an index, as in a
/// monorepo or outside git); or when the two are different repositories (a submodule or embedded clone the parent
/// index already covers, so its files are in that index). A genuine borrowed worktree shares the index root's git
/// common dir; a nested repository does not, so only clearly different common dirs suppress the warning.
pub fn detect_worktree_index_mismatch(
    vcs: &dyn Vcs,
    start_path: &Path,
    index_root: &Path,
) -> Option<WorktreeIndexMismatch> {
    let worktree_root = git_worktree_root(vcs, start_path)?;
    let index_root = canonical_path(index_root);
    if same_directory(&worktree_root, &index_root) {
        return None;
    }
    let index_worktree_root = git_worktree_root(vcs, &index_root)?;
    if !same_directory(&index_worktree_root, &index_root) {
        return None;
    }
    let worktree_common = git_common_dir(vcs, &worktree_root);
    let index_common = git_common_dir(vcs, &index_root);
    if let (Some(a), Some(b)) = (&worktree_common, &index_common) {
        if !same_directory(a, b) {
            return None;
        }
    }
    Some(WorktreeIndexMismatch { worktree_root, index_root })
}
