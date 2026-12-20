//! Git sync hooks, the fork's `src/sync/git-hooks.ts`: an opt-in alternative to the live watcher (off on WSL2
//! `/mnt` drives, see `watch_disabled_reason`) that refreshes the index after commit, merge and checkout. Each project
//! root gets its own marker-delimited block in each hook, and user content is never lost.

mod block_owner;
mod block_owner_new;
mod block_owner_owns;
mod block_roots;
mod default_sync_hooks;
mod git_hook_name;
mod git_hook_name_as_str;
mod git_hook_result;
mod hook_markers;
mod install_git_sync_hook_vcs;
mod install_sync_hook_in;
mod is_effectively_empty;
mod is_git_repo_vcs;
mod is_shell_hook;
mod is_sync_hook_installed_vcs;
mod marker_block;
mod marker_block_with;
mod remove_git_sync_hook_vcs;
mod remove_sync_hook_in;
mod root_key;
mod strip_marker_blocks;
mod sync_hook_installed_in;
mod write_hook;
pub use default_sync_hooks::DEFAULT_SYNC_HOOKS;
pub use git_hook_name::GitHookName;
pub use git_hook_result::GitHookResult;
pub use install_git_sync_hook_vcs::install_git_sync_hook_vcs;
pub use install_sync_hook_in::install_sync_hook_in;
pub use is_git_repo_vcs::is_git_repo_vcs;
pub use is_sync_hook_installed_vcs::is_sync_hook_installed_vcs;
pub use remove_git_sync_hook_vcs::remove_git_sync_hook_vcs;
pub use remove_sync_hook_in::remove_sync_hook_in;
pub use sync_hook_installed_in::sync_hook_installed_in;
#[cfg(test)]
mod block_roots_tests;
#[cfg(test)]
mod git_hook_name_as_str_tests;
#[cfg(test)]
mod is_effectively_empty_tests;
#[cfg(test)]
mod is_shell_hook_tests;
#[cfg(test)]
mod marker_block_tests;
#[cfg(test)]
mod marker_block_with_tests;
