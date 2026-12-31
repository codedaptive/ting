// codechi:test zut
//! The affected command's CLI side: its help, answered before any index is looked for.

use ::cli_support::ASCII_GLYPHS;
use ::shared::PROGRAM_NAME;
use std::path::Path;
use crate::explore_commands::affected_command;

fn run(args: &[&str], cwd: &Path, input: &str) -> (i32, String, String) {
    let args = args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = affected_command(&args, cwd, &ASCII_GLYPHS, &mut input.as_bytes(), &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_help_flags_render_commander_help() {
    let help = format!("Usage: {PROGRAM_NAME} affected [options] [files...]\n\n\
        Find test files affected by changed source files\n\nOptions:\n\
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
        \x20 -h, --help            display help for command\n");
    for flag in ["-h", "--help"] {
        assert_eq!(run(&[flag], Path::new("/"), ""), (0, help.clone(), String::new()));
    }
}
