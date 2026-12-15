//! Argument handling (fork 4fdda779 src/bin/codegraph.ts:2905-2911) and the fork's own `codegraph implementations`
//! tests (4fdda779 __tests__/cli-implementations.test.ts:109-170) on its fixture (beforeAll, lines 40-82), indexed
//! for real and answered as the server answers (`serve`).

use cli_nav_hierarchy::implementations_command;
use ::cli_support_terminal::UNICODE_GLYPHS;
use std::path::Path;

fn run(args: &[&str]) -> (i32, String, String) {
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = implementations_command(&cli_request_fake::no_contact(), &args.iter().map(|s| (*s).to_string()).collect::<Vec<_>>(), Path::new("/unused"), &UNICODE_GLYPHS, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn implementations_rejects_invalid_options_and_operand_counts_before_lookup() {
    assert_eq!(run(&["--bogus"]), (1, "".into(), "error: unknown option '--bogus'\n".into()));
    assert_eq!(run(&[]), (1, "".into(), "error: missing required argument 'symbol'\n".into()));
    assert_eq!(run(&["One", "Two"]), (1, "".into(), "error: too many arguments for 'implementations'. Expected 1 argument but got 2.\n".into()));
}
