//! The explore command's CLI side: its options and help, all answered before any index is looked for. Its
//! not-initialized guidance is an integration test in crates/tessera/tests/cli/tool_form_commands.rs, and its routed
//! answers are the integration tests in crates/tessera/tests/cli/routed_tool_commands.rs and partial_answer_sign.rs.

use ::cli_support_terminal::ASCII_GLYPHS;
use std::path::Path;

use cli_nav_context::explore_command;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = explore_command(&cli_request_fake::no_contact(), &args, cwd, &ASCII_GLYPHS, &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn explore_refuses_unknown_options_and_missing_values_before_index_lookup() {
    assert_eq!(run(&["alpha", "--fresh"], Path::new("/")),
               (1, String::new(), "error: unknown option '--fresh'\n".into()));
    assert_eq!(run(&["alpha", "--checkpoint"], Path::new("/")),
               (1, String::new(), "error: unknown option '--checkpoint'\n".into()));
    assert_eq!(run(&[], Path::new("/")),
               (1, String::new(), "error: missing required argument 'query'\n".into()));
    assert_eq!(run(&["alpha", "--max-files"], Path::new("/")),
               (1, String::new(), "error: option '--max-files <number>' argument missing\n".into()));
}
