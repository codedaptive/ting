//! The root of the working copy a directory is in, as the caller's `Vcs` reports it.

use super::{canonical_path, nearest_existing_directory, Vcs};
use std::path::{Path, PathBuf};

/// The toplevel of `dir`'s working copy as `vcs` reports it, canonical, so a linked spelling of `dir` gives the real
/// root. It asks `vcs` in `dir`'s nearest existing directory. A linked worktree is its own root. None outside a
/// repository, or when the `Vcs` fails.
pub fn working_copy_root(vcs: &dyn Vcs, dir: &Path) -> Option<PathBuf> {
    let cwd = nearest_existing_directory(dir)?;
    let root = vcs.working_copy_root(&cwd).ok()?;
    Some(canonical_path(&root))
}
