//! The worktree hook's own environment, cleared of git variables before it does anything.

use ccvcslib::{git_env_removed, GitEnvPolicy};
use std::ffi::{OsStr, OsString};

/// Calls `remove` with each name in `names` that `GitEnvPolicy::Hook` removes: every `GIT_*` variable (any
/// case) but `GIT_EXEC_PATH`. The hook command passes its process's variable names and `std::env::remove_var`,
/// as the fork's `main.ts` clears its own environment first: Claude Code's environment can carry `GIT_DIR`,
/// `GIT_CEILING_DIRECTORIES` or `GIT_CONFIG_*`, which git obeys over the payload's cwd, and the process lives
/// for one call, so clearing it affects nothing else. A name that is not UTF-8 is left: git's variable names
/// are all ASCII, so it cannot be one of them.
pub fn clear_git_environment(names: impl IntoIterator<Item = OsString>, mut remove: impl FnMut(&OsStr)) {
    for name in git_env_removed(GitEnvPolicy::Hook, names) {
        remove(&name);
    }
}
