use cli_index_status::status_command;
use cli_support_terminal::{Glyphs, PLAIN_COLORS, UNICODE_GLYPHS};
use shared::PROGRAM_NAME;
use std::path::Path;

fn run(args: &[&str], cwd: &Path) -> (i32, String, String) {
    let args = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
    let g = Glyphs { colors: PLAIN_COLORS, ..UNICODE_GLYPHS };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = status_command(&cli_request_fake::no_contact(), &args, cwd, &g, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn help_prints_to_stdout_and_succeeds() {
    assert_eq!(run(&["--help"], Path::new("/unused")), (0,
        format!("Usage: {PROGRAM_NAME} status [options] [path]\n\nShow index status and statistics\n\nOptions:\n  -j, --json  Output as JSON\n  -h, --help  display help for command\n"), String::new()));
}

#[test]
fn parse_error_prints_to_stderr_and_fails() {
    for (args, why) in [
        (&["--strict"][..], "unknown option '--strict'"),
        (&["-jx"], "unknown option '-x'"),
        (&["one", "two", "three"], "too many arguments for 'status'. Expected 1 argument but got 3."),
    ] {
        assert_eq!(run(args, Path::new("/unused")), (1, String::new(), format!("error: {why}\n")));
    }
}
