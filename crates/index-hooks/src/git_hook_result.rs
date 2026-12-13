//! `GitHookResult`: what an install or a removal did.

use std::path::PathBuf;

use crate::git_hook_name::GitHookName;

/// The fork's `GitHookResult`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GitHookResult {
    /// Hooks created or updated (by an install) or stripped (by a removal).
    pub installed: Vec<GitHookName>,
    /// The resolved hooks folder; `None` when the project is not in a repository.
    pub hooks_dir: Option<PathBuf>,
    /// Why nothing happened (not a git repository, a path with a line break, an unwritable hooks folder).
    pub skipped: Option<String>,
    /// Existing hooks left untouched because they are not shell scripts (a Python hook cannot run the block).
    pub unsupported: Vec<GitHookName>,
}
