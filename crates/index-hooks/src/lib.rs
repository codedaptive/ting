//! Install and remove the project’s own sync blocks in git hooks.

mod block_owner;
mod block_roots;
mod default_sync_hooks;
mod git_hook_name;
mod git_hook_result;
mod hook_markers;
mod install_git_sync_hook_vcs;
mod install_sync_hook_in;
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
