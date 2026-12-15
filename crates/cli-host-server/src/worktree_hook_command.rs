//! `worktree-hook`: the worktree PreToolUse hook as a command of the one binary.

use ::server_host_hook::hook::clear_git_environment;
use ::server_host_hook::hook::run_worktree_hook;
use std::io::{Read, Write};

/// Runs the hook on `stdin` and `stdout` and returns its exit code, always 0, as the fork's
/// `worktree-hook/main.ts`: this process's `GIT_*` variables but `GIT_EXEC_PATH` are removed first, then the
/// whole payload is read and the one JSON line, or nothing, is printed. Every failure ends as no output.
/// Arguments after the command name are ignored: the hook settings name the command alone, and refusing an
/// argument would turn a hook that may only adjust a call into one that reports an error on every call.
pub fn worktree_hook_command(stdin: &mut dyn Read, stdout: &mut dyn Write) -> i32 {
    let names: Vec<_> = std::env::vars_os().map(|(name, _)| name).collect();
    clear_git_environment(names, |name| std::env::remove_var(name));
    run_worktree_hook(stdin, stdout)
}
