//! What a session was launched in, fixed once when the session is created.

use std::path::PathBuf;

/// The repository a session answers for (spec item 4), resolved from its launch directory by
/// `resolve_repo_anchor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepoAnchor {
    /// Realpath of the launch directory; a relative `projectPath` resolves against it.
    pub launch_dir: PathBuf,
    /// Git worktree root of `launch_dir` (realpath), or `launch_dir` itself when it is not in git.
    pub root: PathBuf,
    /// Canonical git common dir, shared by every worktree of the repository; None outside git.
    pub common_dir: Option<PathBuf>,
}
