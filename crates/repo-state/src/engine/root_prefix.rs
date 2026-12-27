use std::path::{Path, PathBuf};

use crate::{git_worktree_root, Vcs};
use ::shared::git::canonical_path;

pub fn root_prefix<V: Vcs + ?Sized>(vcs: &V, root: &Path) -> Option<(PathBuf, String)> {
    let top = git_worktree_root(vcs, root)?;
    let below = canonical_path(root).strip_prefix(&top).ok()?.to_path_buf();
    let prefix = below
        .components()
        .map(|part| format!("{}/", part.as_os_str().to_string_lossy()))
        .collect();
    Some((top, prefix))
}
