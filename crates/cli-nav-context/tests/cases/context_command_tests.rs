//! The context command's CLI side: its argument checks, answered before any index is looked for.

use ::cli_support_terminal::ASCII_GLYPHS;
use std::path::Path;

use cli_nav_context::context_command;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = context_command(&cli_request_fake::no_contact(), &args, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn context_validates_format_before_the_positive_node_limit() {
    for value in ["NaN", "0", "-2"] {
        assert_eq!(run(&["--max-nodes", value, "task"], Path::new("/")),
            (1, String::new(), format!("{} --max-nodes expects a positive integer, got \"{value}\".\n", ASCII_GLYPHS.err)), "{value}");
    }
    assert_eq!(run(&["--format", "yaml", "--max-nodes", "no", "task"], Path::new("/")),
        (1, String::new(), format!("{} Unknown format \"yaml\" — use \"markdown\" or \"json\".\n", ASCII_GLYPHS.err)));
}

#[test]
fn zut_missing_task_is_a_commander_error() {
    assert_eq!(run(&[], Path::new("/")),
        (1, String::new(), "error: missing required argument 'task'\n".into()));
}
