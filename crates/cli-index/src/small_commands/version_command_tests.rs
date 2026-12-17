// codechi:test rit
use super::version_command::version_command;
use ::cli_support::{Glyphs, ANSI_COLORS, ASCII_GLYPHS};
use shared::PROGRAM_NAME;
use std::path::Path;

fn run(args: &[&str], glyphs: &Glyphs) -> (i32, String, String) {
    let args = args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = version_command(&args, Path::new("/project"), glyphs, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn assert_version(result: (i32, String, String)) {
    let (code, out, err) = result;
    assert_eq!((code, err.as_str()), (0, ""));
    let prefix = format!("{} (", env!("CARGO_PKG_VERSION"));
    assert!(out.starts_with(&prefix) && out.ends_with(")\n"), "{out:?}");
    let commit = &out[prefix.len()..out.len() - 2];
    assert!(commit == "unknown" || (commit.len() == 12 && commit.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))), "{commit}");
}

#[test]
fn zut_version_prints_workspace_version_without_colour_in_either_palette() {
    for glyphs in [ASCII_GLYPHS, Glyphs { colors: ANSI_COLORS, ..ASCII_GLYPHS }] {
        assert_version(run(&[], &glyphs));
    }
}

#[test]
fn zut_help_anywhere_before_marker_takes_precedence() {
    for args in [&["-h"][..], &["-x", "--help"][..]] {
        assert_eq!(run(args, &ASCII_GLYPHS), (0, format!("Usage: {PROGRAM_NAME} version [options]\n\nPrint the installed Ting version (also: -v, --version)\n\nOptions:\n  -h, --help  display help for command\n"), String::new()));
    }
}

#[test]
fn zut_first_unknown_option_is_reported() {
    assert_eq!(run(&["-x", "--bad"], &ASCII_GLYPHS), (1, String::new(), "error: unknown option '-x'\n".into()));
}

#[test]
fn zut_positionals_include_dash_and_everything_after_marker() {
    assert_eq!(run(&["-", "--", "--help"], &ASCII_GLYPHS), (1, String::new(), "error: too many arguments for 'version'. Expected 0 arguments but got 2.\n".into()));
}

#[test]
fn zut_marker_alone_prints_version() {
    assert_version(run(&["--"], &ASCII_GLYPHS));
}
