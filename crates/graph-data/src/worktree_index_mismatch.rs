//! `WorktreeIndexMismatch`: a worktree answering from another worktree's index.

use std::path::PathBuf;

/// The fork's `WorktreeIndexMismatch`, found by `detect_worktree_index_mismatch`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorktreeIndexMismatch {
    /// The git working tree the call was made from.
    pub worktree_root: PathBuf,
    /// The (different) working tree whose index is being used.
    pub index_root: PathBuf,
}
