//! The worktree PreToolUse hook (spec item 7): a Claude Code hook on `mcp__ccting__.*` that sets the call's
//! `projectPath` to the git root of the calling agent's `cwd`.

pub mod clear_git_environment;
mod decide_hook_output;
pub mod run_worktree_hook;
pub use clear_git_environment::clear_git_environment;
pub use decide_hook_output::decide_hook_output;
pub use run_worktree_hook::run_worktree_hook;
