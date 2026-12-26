use std::path::{Path, PathBuf};

use ::shared::git::canonical_path;
use crate::Vcs;

pub fn git_worktree_root<V: Vcs + ?Sized>(vcs: &V, dir: &Path) -> Option<PathBuf> {
    vcs.working_copy_root(dir).ok().map(|root| canonical_path(&root))
}
