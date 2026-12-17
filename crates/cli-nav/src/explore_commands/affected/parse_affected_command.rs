//! `parse_affected_command`: the `affected` command's words, read the same way in the CLI and in the server
//! (`codegraph.ts:3018-3052` at `4fdda779`).

use crate::nav_commands::support::{nav_error, parse_nav_args, NavArgs};
use ::cli_support::Glyphs;
use ::shared::PROGRAM_NAME;
use std::io::Write;

/// The prefix of the command's failure lines.
pub(super) const FAILURE: &str = "Affected analysis failed";

const AFFECTED_OPTIONS: &[&str] = &[
    "-p, --path <path>",
    "--stdin",
    "-d, --depth <number>",
    "-f, --filter <glob>",
    "--level <word>",
    "-j, --json",
    "-q, --quiet",
];

/// Commander's help after the usage line, in its 80-column layout: the filter's description wraps under the
/// description column.
const AFFECTED_HELP: &str = "Find test files affected by changed source files\n\nOptions:\n\
    \x20 -p, --path <path>     Project path\n\
    \x20 --stdin               Read file list from stdin (one per line)\n\
    \x20 -d, --depth <number>  Max dependency traversal depth (default: \"5\")\n\
    \x20 -f, --filter <glob>   Glob for the files that count as tests, matched against\n\
    \x20                       the whole name: \"*_test.go\" matches the file name at\n\
    \x20                       any depth, \"e2e/*.spec.ts\" that folder at any depth,\n\
    \x20                       \"/tests/**/*.py\" from the project root only\n\
    \x20 --level <word>        Keep only this declared level\n\
    \x20 -j, --json            Output as JSON\n\
    \x20 -q, --quiet           Only output file paths, no decoration\n\
    \x20 -h, --help            display help for command\n";

/// The parsed words, or the exit status once their answer is written: a usage error on `err` (1), or help on
/// `out` (0).
pub(super) fn parse_affected_command(
    args: &[String],
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<NavArgs, i32> {
    let options = parse_nav_args("affected", args, AFFECTED_OPTIONS, usize::MAX).map_err(|message| {
        let _ = writeln!(err, "{message}");
        1
    })?;
    if options.options.contains_key("--help") {
        return Err(match write!(out, "Usage: {PROGRAM_NAME} affected [options] [files...]\n\n{AFFECTED_HELP}") {
            Ok(()) => 0,
            Err(error) => nav_error(glyphs, err, &format!("{FAILURE}: {error}")),
        });
    }
    Ok(options)
}
