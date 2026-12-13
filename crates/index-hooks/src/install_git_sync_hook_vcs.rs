//! `install_git_sync_hook_vcs`: install or update the sync block in a git repository's hooks.

use std::path::Path;

use crate::install_sync_hook_in::install_sync_hook_in;
use crate::git_hook_name::GitHookName;
use crate::git_hook_result::GitHookResult;
use ::repo_state::GitVcs;

/// `install_sync_hook_in` over `git`, with the hooks folder `GitVcs::hooks_dir` reports (which honours
/// `core.hooksPath` and a linked worktree's shared hooks folder); skipped when it has none.
pub fn install_git_sync_hook_vcs(git: &GitVcs, project_root: &Path, hooks: &[GitHookName]) -> GitHookResult {
    install_sync_hook_in(git, project_root, git.hooks_dir(project_root).ok(), hooks)
}
