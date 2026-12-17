// codechi:test zut
//! Tests routing and running working-directory commands.

use super::run_cwd_command::run_cwd_command;
use ::cli_support::ASCII_GLYPHS;
use std::path::Path;

#[test]
fn zut_unknown_word_returns_none_without_output() {
    let mut out = Vec::new();
    let mut err = Vec::new();

    assert_eq!(
        run_cwd_command("bogus", &[], Path::new("/ccting-run-cwd-command-tests-no-index"), &ASCII_GLYPHS, &mut out, &mut err),
        None
    );
    assert!(out.is_empty());
    assert!(err.is_empty());
}

#[test]
fn zut_version_prints_the_workspace_version_and_build_commit() {
    let mut out = Vec::new();
    let mut err = Vec::new();

    assert_eq!(
        run_cwd_command("version", &[], Path::new("/ccting-run-cwd-command-tests-no-index"), &ASCII_GLYPHS, &mut out, &mut err),
        Some(0)
    );
    let out = String::from_utf8(out).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    assert!(out.starts_with(&format!("{version} (")) && out.ends_with(")\n") && out.len() > format!("{version} ()\n").len(), "{out:?}");
    assert!(err.is_empty());
}

#[test]
fn zut_version_flag_discards_following_arguments() {
    let mut out = Vec::new();
    let mut err = Vec::new();

    assert_eq!(
        run_cwd_command("--version", &["extra".to_string()], Path::new("/ccting-run-cwd-command-tests-no-index"), &ASCII_GLYPHS, &mut out, &mut err),
        Some(0)
    );
    let out = String::from_utf8(out).unwrap();
    let version = env!("CARGO_PKG_VERSION");
    assert!(out.starts_with(&format!("{version} (")) && out.ends_with(")\n") && out.len() > format!("{version} ()\n").len(), "{out:?}");
    assert!(err.is_empty());
}
