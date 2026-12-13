//! `SiblingIndex`: one worktree of a repository as the nearest-sibling choice sees it.

use std::path::PathBuf;

/// A worktree, its HEAD commit and whether it holds a complete index. The caller builds these (from
/// `list_git_worktrees` and the store's view of each folder), so the choice itself is pure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiblingIndex {
    /// Canonical, as `list_git_worktrees` reports it.
    pub worktree: PathBuf,
    pub commit: Option<ccvcslib::Revision>,
    pub indexed: bool,
}
