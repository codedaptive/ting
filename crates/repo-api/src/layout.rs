//! Repository boundaries and worktree relationships.

use crate::*;
use std::path::{Path, PathBuf};

/// The marker at a directory itself, without searching parent directories.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorktreeLink {
    Absent,
    Folder,
    Linked { admin: PathBuf, common: Option<PathBuf> },
    Unknown,
}

/// Resolve files and missing descendants through their nearest existing directory.
pub trait RepositoryPaths {
    /// Read a checkout marker even when Git can no longer open the repository.
    fn worktree_link(&self, dir: &Path) -> Answer<WorktreeLink>;
    /// Find the files that signal changes to HEAD.
    fn head_watch_paths(&self, dir: &Path) -> Answer<Vec<PathBuf>>;
    /// Find the canonical checkout root, including linked checkouts.
    fn working_copy_root(&self, path: &Path) -> Option<PathBuf>;
    /// Find the canonical store shared by all checkouts of this repository.
    fn common_dir(&self, path: &Path) -> Option<PathBuf>;
    /// Find the closest checkout marker without starting a process.
    fn root_by_stat(&self, path: &Path) -> Option<PathBuf>;
}

/// List worktrees either from a path inside one or from a verified store.
pub trait Worktrees {
    /// Keep the order and optional heads reported by the repository.
    fn worktrees(&self, path: &Path) -> Option<Vec<GitWorktreeEntry>>;
    /// Reject a directory that belongs to a different store.
    fn roots_of_store(&self, store: &Path) -> Option<Vec<PathBuf>>;
}

/// Decide whether a path belongs to the index being used.
pub trait RepositoryLayout {
    /// Distinguish embedded repositories from linked copies of the same repository.
    fn nested(&self, path: &Path, index: &Path) -> NestedVerdict;
    /// Identify an index borrowed from another checkout of the same repository.
    fn mismatch(&self, path: &Path, index: &Path) -> Option<WorktreeIndexMismatch>;
    /// Verify a worktree link or, when permitted, its recorded store.
    fn locate(&self, tree: &Path, recorded: Option<&Path>) -> Option<LocatedRepository>;
    /// Compare a checkout against listed roots by directory identity.
    fn membership(&self, tree: &Path, listed: &[PathBuf]) -> ListingVerdict;
}

/// Measure disk changes against a particular index and scan configuration.
pub trait IndexChanges {
    /// Count inline using the open reader.
    fn count(&self, root: &Path) -> Answer<PendingChangeCounts>;
    /// Return no count when the measurement cannot finish within its budget.
    fn measure(&self, root: &Path) -> Answer<Option<PendingChangeCounts>>;
}
