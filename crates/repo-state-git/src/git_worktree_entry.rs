//! `GitWorktreeEntry`: one working tree of a repository.

use std::path::PathBuf;

/// The fork's `GitWorktreeEntry`, one block of `git worktree list --porcelain`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitWorktreeEntry {
    /// The working tree's folder, canonical (kept as listed when it no longer exists).
    pub path: PathBuf,
    /// Its HEAD commit; `None` for a bare repository entry, or a HEAD git did not report.
    pub head: Option<String>,
}
