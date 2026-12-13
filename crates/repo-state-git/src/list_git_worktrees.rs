//! `list_git_worktrees`: every working tree of a folder's repository, with its HEAD commit.

use std::path::Path;

use super::GitWorktreeEntry;
use ::shared::git::canonical_path;
use ::shared::git::nearest_existing_directory;
use crate::Vcs;

/// The fork's `listGitWorktrees`: the main checkout and each linked worktree (prunable ones whose folder is gone
/// included), in the order `Vcs::sibling_working_copies` gives them, asked in `dir`'s nearest existing folder;
/// each root canonical (kept as listed when it no longer exists). `None` when `dir` is not in a repository or the
/// version-control system failed.
pub fn list_git_worktrees(vcs: &dyn Vcs, dir: &Path) -> Option<Vec<GitWorktreeEntry>> {
    let cwd = nearest_existing_directory(dir)?;
    let siblings = vcs.sibling_working_copies(&cwd).ok()?;
    Some(
        siblings
            .into_iter()
            .map(|s| GitWorktreeEntry { path: canonical_path(&s.root), head: s.revision.map(|r| r.0) })
            .collect(),
    )
}
