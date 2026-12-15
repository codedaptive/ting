//! `stdin_route`: which command runs from the working directory with stdin for a command word.

use std::io::{Read, Write};
use std::path::Path;

use ::cli_support_terminal::Glyphs;

/// A command that takes its arguments, the working directory, the terminal's glyphs, stdin, stdout and stderr.
pub type StdinCommand = fn(&cli_support_requests::Server, &[String], &Path, &Glyphs, &mut dyn Read, &mut dyn Write, &mut dyn Write) -> i32;

/// The command `command` names, or `None` for a word that is not one of them: `affected`, which reads more changed
/// files from stdin under `--stdin` (fork codegraph.ts `affected`), and `parse-check`, which reads the file's new
/// text from stdin (the CLI form of `parse_check`).
pub fn stdin_route(command: &str) -> Option<StdinCommand> {
    match command {
        "affected" => Some(::cli_nav_affected::affected_command),
        "parse-check" => Some(::cli_host_xiu::parse_check_command),
        _ => None,
    }
}
