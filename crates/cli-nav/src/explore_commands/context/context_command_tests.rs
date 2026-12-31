// codechi:test zut
//! The context command's CLI side: its argument checks, answered before any index is looked for.

use ::cli_support::ASCII_GLYPHS;
use ::shared::PROGRAM_NAME;
use std::path::Path;

use crate::explore_commands::context_command;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = context_command(&args, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_invalid_max_nodes_has_exact_diagnostic() {
    for value in ["NaN", "0", "-2"] {
        assert_eq!(run(&["--max-nodes", value, "task"], Path::new("/")),
            (1, String::new(), format!("{} --max-nodes expects a positive integer, got \"{value}\".\n", ASCII_GLYPHS.err)), "{value}");
    }
}

#[test]
fn zut_format_is_validated_before_max_nodes_and_initialization() {
    assert_eq!(run(&["--format", "yaml", "--max-nodes", "no", "task"], Path::new("/")),
        (1, String::new(), format!("{} Unknown format \"yaml\" — use \"markdown\" or \"json\".\n", ASCII_GLYPHS.err)));
}

#[test]
fn zut_max_nodes_is_validated_before_initialization() {
    assert_eq!(run(&["--max-nodes", "no", "task"], Path::new("/")),
        (1, String::new(), format!("{} --max-nodes expects a positive integer, got \"no\".\n", ASCII_GLYPHS.err)));
}

#[test]
fn zut_missing_task_is_a_commander_error() {
    assert_eq!(run(&[], Path::new("/")),
        (1, String::new(), "error: missing required argument 'task'\n".into()));
}

#[test]
fn zut_help_flags_print_commander_help_without_a_task() {
    let help = format!("Usage: {PROGRAM_NAME} context [options] <task...>\n\n\
        Build context for a task: relevant symbols, relationships, and code blocks\n\nOptions:\n\
        \x20 -p, --path <path>         Project path\n\
        \x20 -f, --format <format>     Output format: markdown or json (default:\n\
        \x20                           \"markdown\")\n\
        \x20 -n, --max-nodes <number>  Maximum number of symbols to include\n\
        \x20 --no-code                 Omit code blocks (structure only)\n\
        \x20 -h, --help                display help for command\n");
    for flag in ["-h", "--help"] {
        assert_eq!(run(&[flag], Path::new("/")), (0, help.clone(), String::new()), "{flag}");
    }
}
