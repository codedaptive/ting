use cli_index_small::version_command;
use ::cli_support_terminal::{Glyphs, ASCII_GLYPHS};
use shared::PROGRAM_NAME;
use std::path::Path;

fn run(args: &[&str], glyphs: &Glyphs) -> (i32, String, String) {
    let args = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = version_command(&args, Path::new("/project"), glyphs, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn zut_help_anywhere_before_marker_takes_precedence() {
    for args in [&["-h"][..], &["-x", "--help"][..]] {
        assert_eq!(run(args, &ASCII_GLYPHS), (0, format!("Usage: {PROGRAM_NAME} version [options]\n\nPrint the installed Ting version (also: -v, --version)\n\nOptions:\n  -h, --help  display help for command\n"), String::new()));
    }
}

#[test]
fn version_refuses_unknown_options_and_counts_operands_after_the_marker() {
    assert_eq!(run(&["-x", "--bad"], &ASCII_GLYPHS), (1, String::new(), "error: unknown option '-x'\n".into()));
    assert_eq!(run(&["-", "--", "--help"], &ASCII_GLYPHS), (1, String::new(), "error: too many arguments for 'version'. Expected 0 arguments but got 2.\n".into()));
}
