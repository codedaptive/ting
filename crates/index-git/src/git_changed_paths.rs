//! `git_changed_paths`: the paths below a root that the version-control system reports as changed.

use std::path::Path;

use ::repo_state::Vcs;

/// The root-relative paths `vcs.dirty_paths` reports under `root` (modified, staged, deleted, renamed from and to,
/// unmerged, untracked), in its order; `None` when it cannot answer (not a working copy, the system missing or
/// failing). The fork's `getGitChangedFiles` gives the same paths split by kind; every caller here takes their
/// union. Its descent into embedded repositories and its source-file filter are not done: an extra path only adds a
/// candidate the hash comparison settles.
pub fn git_changed_paths(vcs: &dyn Vcs, root: &Path) -> Option<Vec<String>> {
    vcs.dirty_paths(root).ok()
}
