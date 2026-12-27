use std::collections::HashSet;
use std::path::{Path, MAIN_SEPARATOR};

use crate::{git_worktree_root, Vcs};
use ::shared::git::canonical_path;
use ::vcs::WorkTreeState;

pub(super) fn tracked_left_out<V: Vcs + ?Sized>(vcs: &V, root: &Path) -> HashSet<String> {
    let Some(top) = git_worktree_root(vcs, root) else {
        return HashSet::new();
    };
    let folder = canonical_path(root);
    let Ok(prefix) = folder.strip_prefix(top) else {
        return HashSet::new();
    };
    vcs.tracked_entries(root)
        .unwrap_or_default()
        .into_iter()
        .filter(|entry| entry.state == WorkTreeState::LeftOut)
        .filter_map(|entry| {
            let path = entry.path.strip_prefix(prefix).ok()?;
            Some(path.to_string_lossy().replace(MAIN_SEPARATOR, "/"))
        })
        .collect()
}
