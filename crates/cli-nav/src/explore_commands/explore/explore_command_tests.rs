// codechi:test zut
//! The explore command's CLI side: its options and help, all answered before any index is looked for. Its
//! not-initialized guidance is an integration test in crates/tessera/tests/cli/tool_form_commands.rs, and its routed
//! answers are the integration tests in crates/tessera/tests/cli/routed_tool_commands.rs and partial_answer_sign.rs.

use ::cli_support::ASCII_GLYPHS;
use ::shared::PROGRAM_NAME;
use std::path::Path;

use crate::explore_commands::explore_command;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = explore_command(&args, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_fresh_is_an_unknown_option() {
    assert_eq!(run(&["alpha", "--fresh"], Path::new("/")),
               (1, String::new(), "error: unknown option '--fresh'\n".into()));
}

#[test]
fn zut_checkpoint_is_an_unknown_option() {
    assert_eq!(run(&["alpha", "--checkpoint"], Path::new("/")),
               (1, String::new(), "error: unknown option '--checkpoint'\n".into()));
}

#[test]
fn zut_missing_query_is_reported_on_stderr() {
    assert_eq!(run(&[], Path::new("/")),
               (1, String::new(), "error: missing required argument 'query'\n".into()));
}

#[test]
fn zut_missing_max_files_value_is_reported_on_stderr() {
    assert_eq!(run(&["alpha", "--max-files"], Path::new("/")),
               (1, String::new(), "error: option '--max-files <number>' argument missing\n".into()));
}

#[test]
fn zut_both_help_flags_print_commander_help() {
    let help = format!("Usage: {PROGRAM_NAME} explore [options] <query...>\n\n\
        Explore an area: relevant symbols' source + call paths in one shot (same output\n\
        as the explore MCP tool)\n\n\
        Edge confidence is a ranking of how the edge was bound, not a probability.\n\n\
        Tokens saved: when the line is on, a text answer opens with\n\
        `[ccting] saved ≈ N tokens (estimate)`, an estimate of the reading it replaced\n\
        (the files holding the symbols it shows, at characters / 4, less the answer).\n\
        It is off by default; `savings_line = true` in ~/.config/ccting/config.toml,\n\
        CCTING_TOKENS_SAVED=1 or a session key turns it on.\n\
        Every estimate is logged to ~/.local/state/ccting/savings.jsonl;\n\
        `{PROGRAM_NAME} stats` sums them.\n\n\
        Options:\n\
        \x20 -p, --path <path>     Project path\n\
        \x20 --max-files <number>  Maximum number of files to include source from\n\
        \x20 -h, --help            display help for command\n");
    for flag in ["-h", "--help"] {
        assert_eq!(run(&[flag], Path::new("/")), (0, help.clone(), String::new()), "{flag}");
    }
}
