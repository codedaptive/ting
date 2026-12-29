use std::collections::HashSet;
use std::path::{Path, MAIN_SEPARATOR};

use crate::{git_worktree_root, Vcs};
use ::shared::git::canonical_path;
use ::vcs::WorkTreeState;

pub(super) fn tracked_left_out<V: Vcs + ?Sized>(vcs: &V, root: &Path) -> Option<HashSet<String>> {
    let top = git_worktree_root(vcs, root)?;
    let folder = canonical_path(root);
    let prefix = folder.strip_prefix(top).ok()?;
    Some(
        vcs.tracked_entries(root)
            .ok()?
            .into_iter()
            .filter(|entry| entry.state == WorkTreeState::LeftOut)
            .filter_map(|entry| {
                let path = entry.path.strip_prefix(prefix).ok()?;
                Some(path.to_string_lossy().replace(MAIN_SEPARATOR, "/"))
            })
            .collect(),
    )
}
