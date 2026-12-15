//! Argument handling before any index is looked for; in `integration`, the answers over real temp indexes as the
//! server gives them (`serve`).

use cli_nav_cycles::cycles_command;
use ::cli_support_terminal::UNICODE_GLYPHS;
use std::path::Path;

fn run(args: &[&str]) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_string()).collect();
    let mut out = Vec::new();
    let mut err = Vec::new();
    let status = cycles_command(&cli_request_fake::no_contact(), &args, Path::new("/"), &UNICODE_GLYPHS, &mut out, &mut err);
    (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn cycles_rejects_invalid_options_and_operand_counts_before_lookup() {
    assert_eq!(run(&["--bogus"]), (1, String::new(), "error: unknown option '--bogus'\n".to_string()));
    assert_eq!(run(&["first", "second"]), (1, String::new(), "error: too many arguments for 'cycles'. Expected 1 argument but got 2.\n".to_string()));
}
