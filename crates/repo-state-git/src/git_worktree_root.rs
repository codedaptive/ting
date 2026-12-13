//! `git_worktree_root`: the working-tree root a folder belongs to.

use std::path::{Path, PathBuf};

use ::shared_paths::canonical_path;
use crate::Vcs;

/// The fork's `gitWorktreeRoot`: `Vcs::working_copy_root` asked in `dir`, canonical. The main checkout and each
/// linked worktree report their own distinct root, which is the distinction worktree detection relies on. `None`
/// when `dir` is not in a repository or the version-control system could not answer.
pub fn git_worktree_root(vcs: &dyn Vcs, dir: &Path) -> Option<PathBuf> {
    vcs.working_copy_root(dir).ok().map(|root| canonical_path(&root))
}
