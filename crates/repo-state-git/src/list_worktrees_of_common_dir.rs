//! `list_worktrees_of_common_dir`: the worktree roots git lists for a repository named by its common dir.

use std::path::{Path, PathBuf};

use ::shared_paths::canonical_path;

use crate::Vcs;

/// The listing half of the fork's teardown judgement (teardown.ts:349-383, fork 4fdda779), where
/// `git --git-dir=<common> worktree list --porcelain` fails for a folder that is not a repository. Here
/// `Vcs::shared_store` is asked in `common_dir` first: only when it names `common_dir` itself (both canonical) is
/// `Vcs::sibling_working_copies` asked there, and its roots come back as git printed them, not canonicalized
/// (`worktree_in_listing` compares them by directory identity). A store elsewhere (a plain folder inside another
/// repository) or any error gives `None`. A store replaced between the two calls is not caught: the same race the
/// fork has between locating the repository and its git call.
pub fn list_worktrees_of_common_dir(vcs: &dyn Vcs, common_dir: &Path) -> Option<Vec<PathBuf>> {
    let store = vcs.shared_store(common_dir).ok()?;
    if canonical_path(&store) != canonical_path(common_dir) {
        return None;
    }
    vcs.sibling_working_copies(common_dir).ok().map(|copies| copies.into_iter().map(|copy| copy.root).collect())
}
