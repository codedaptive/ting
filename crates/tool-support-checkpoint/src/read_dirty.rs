//! `read_dirty`: what a checkpoint says about the uncommitted changes under a project root (fork 4fdda779
//! checkpoint.ts, computeUncommittedHash).

use std::path::Path;

use ::repo_state::Vcs;

use crate::uncommitted_hash::uncommitted_hash;
use crate::Dirty;

/// `Dirty::Hash` of the uncommitted paths `Vcs::uncommitted_paths` reports for `root`, each named relative to the
/// working copy's top level, paired with its working-tree content and already in the fork's order. `Dirty::None` when
/// nothing changed or the vcs cannot answer, as the fork's null hash.
pub(crate) fn read_dirty(root: &Path, vcs: &dyn Vcs) -> Dirty {
    match vcs.uncommitted_paths(root) {
        Ok(paths) if !paths.is_empty() => Dirty::Hash(uncommitted_hash(&paths)),
        Ok(_) | Err(_) => Dirty::None,
    }
}
