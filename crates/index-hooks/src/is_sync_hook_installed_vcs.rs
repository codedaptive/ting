//! `is_sync_hook_installed_vcs`: whether the project's sync block is in any of a git repository's hooks.

use std::path::Path;

use crate::sync_hook_installed_in::sync_hook_installed_in;
use crate::git_hook_name::GitHookName;
use ::repo_state::GitVcs;

/// `sync_hook_installed_in` over `git`, with the hooks folder `GitVcs::hooks_dir` reports; false when it has none.
pub fn is_sync_hook_installed_vcs(git: &GitVcs, project_root: &Path, hooks: &[GitHookName]) -> bool {
    sync_hook_installed_in(git, project_root, git.hooks_dir(project_root).ok(), hooks)
}
