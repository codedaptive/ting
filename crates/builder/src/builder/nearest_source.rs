use std::path::{Path, PathBuf};

use crate::folder::is_rebuild_in_progress_in;
use crate::seed::sibling_indexes;
use ::repo_state::{git_worktree_root, list_git_worktrees, pick_nearest_indexed_sibling, GitCommitDistance};
use ::shared::git::default_vcs;

pub(super) fn nearest_source(path: &Path, folder: Option<&str>) -> Option<(PathBuf, PathBuf)> {
    let vcs = default_vcs();
    let worktree = git_worktree_root(&vcs, path)?;
    let entries = list_git_worktrees(&vcs, &worktree)?;
    let siblings = sibling_indexes(&entries, &|p| is_rebuild_in_progress_in(p, folder), folder);
    let distance = GitCommitDistance { vcs: &vcs, dir: worktree.clone() };
    let source = pick_nearest_indexed_sibling(&worktree, &siblings, &distance)?;
    Some((worktree, source))
}
