//! Tests routing and running working-directory commands.

use cli_routes::run_cwd_command;
use ::cli_support_terminal::ASCII_GLYPHS;
use std::path::Path;

#[test]
fn zut_unknown_word_returns_none_without_output() {
    let mut out = Vec::new();
    let mut err = Vec::new();

    assert_eq!(
        run_cwd_command(&cli_request_fake::no_contact(), "bogus", &[], Path::new("/ccting-run-cwd-command-tests-no-index"), &ASCII_GLYPHS, &mut out, &mut err),
        None
    );
    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn version_and_its_alias_print_the_build_stamp_and_the_alias_ignores_extra_arguments() {
    for (name, args) in [("version", vec![]), ("--version", vec!["extra".to_string()]), ("-v", vec![])] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run_cwd_command(&cli_request_fake::no_contact(), name, &args, Path::new("/unused"), &ASCII_GLYPHS, &mut out, &mut err), Some(0));
        let out = String::from_utf8(out).unwrap();
        let version = env!("CARGO_PKG_VERSION");
        let stamp = out.strip_prefix(&format!("{version} (")).and_then(|text| text.strip_suffix(")\n"));
        assert!(stamp.is_some_and(|commit| !commit.is_empty()), "{out:?}");
        assert!(err.is_empty());
    }
}
