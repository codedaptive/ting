// codechi:test rit
//! The built binary run with no command: it prints the top-level usage, naming itself by `PROGRAM_NAME`.

use crate::bounded_output::{bounded_output, LIMIT};
use crate::process_slot::process_slot;
use std::process::{Command, Stdio};
use ::shared::PROGRAM_NAME;

#[test]
fn validation_executable_hints_use_program_name_in_top_level_usage() {
    let _slot = process_slot(false);
    let out = bounded_output(
        Command::new(env!("CARGO_BIN_EXE_ccting")).stdin(Stdio::null()),
        None,
        LIMIT,
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        format!(
            "Usage: {PROGRAM_NAME} serve --mcp [--focus <dir>]... [-p <path>] | {PROGRAM_NAME} daemon [--stop] | {PROGRAM_NAME} \
             botlink ping|list|call|rpc | {PROGRAM_NAME} worktree-hook | {PROGRAM_NAME} builder | {PROGRAM_NAME} init|uninit|index|sync [path] \
             | {PROGRAM_NAME} node|files|callers|callees|impact [args]\n"
        )
    );
}
