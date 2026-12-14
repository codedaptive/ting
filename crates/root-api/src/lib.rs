//! The repository boundary and the observations needed to select an index.
use std::path::{Path, PathBuf};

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

/// Query the checkout and index without opening a project.
pub trait RootProbe: Send + Sync {
    /// Resolve directory links and keep any missing suffix.
    fn canonical(&self, path: &Path) -> PathBuf;
    /// Return the shared Git store, including for a linked worktree.
    fn common_dir(&self, path: &Path) -> Option<PathBuf>;
    /// Ask Git for the working copy containing the path.
    fn worktree(&self, path: &Path) -> Option<PathBuf>;
    /// Find the closest checkout marker without asking Git.
    fn marker_root(&self, path: &Path) -> Option<PathBuf>;
    /// Return true only if the nested repository check positively permits the ancestor.
    fn not_nested(&self, path: &Path, ancestor: &Path) -> bool;
    /// Check for an initialized index in this exact directory and data folder.
    fn initialized(&self, root: &Path, folder: Option<&str>) -> bool;
}

#[cfg(feature = "contracts")]
pub mod contracts;
