//! The worktree hook end to end: stdin in, at most one line out, exit code 0.

use super::decide_hook_output;
use std::io::{Read, Write};

/// Reads the whole hook payload from `stdin`, writes `decide_hook_output`'s line plus a newline to `stdout`
/// (or nothing), and returns the exit code: always 0. Exit 2 is the one code that blocks a PreToolUse call,
/// and a hook that only adjusts an argument must never stop a call, so every failure (an unreadable stdin, a
/// closed stdout) ends as no output and 0.
pub fn run_worktree_hook(stdin: &mut dyn Read, stdout: &mut dyn Write) -> i32 {
    let mut payload = String::new();
    if stdin.read_to_string(&mut payload).is_err() {
        payload.clear();
    }
    if let Some(line) = decide_hook_output(&payload) {
        // A closed stdout has nobody to tell; the exit code stays 0.
        let _ = writeln!(stdout, "{line}");
        let _ = stdout.flush();
    }
    0
}
