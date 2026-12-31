// codechi:test rit
use super::run_index;
use crate::index_support::IndexOptions;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;
use ::store::location::DEFAULT_INDEX_DIR;
use ::shared::PROGRAM_NAME;
use std::io::Cursor;

#[test]
fn rit_ansi_uninitialized_index_colors_error_and_guidance() {
    let tmp = TempDir::new("cli-index-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    assert_eq!(run_index(&tmp.path, &IndexOptions::default(), false, &ServeEnv::default(), &g, &mut Cursor::new(""), &mut out, &mut err).unwrap(), 1);
    assert_eq!(String::from_utf8(err).unwrap(), format!("\x1b[31m✗\x1b[0m Ting not initialized in {}\n", tmp.path.display()));
    assert_eq!(String::from_utf8(out).unwrap(), format!("\x1b[34mℹ\x1b[0m Run \"{PROGRAM_NAME} init\" first\n"));
}

#[test]
fn ansi_index_refusal_colors_the_error_glyph() {
    let tmp = TempDir::new("cli-index-refusal-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let env = ServeEnv { home: Some(tmp.path.clone()), ..ServeEnv::default() };
    let mut err = Vec::new();
    assert_eq!(run_index(&tmp.path, &IndexOptions::default(), false, &env, &g, &mut Cursor::new(""), &mut Vec::new(), &mut err).unwrap(), 1);
    assert!(String::from_utf8(err).unwrap().starts_with("\x1b[31m✗\x1b[0m Refusing to index "));
}

#[test]
fn rit_quiet_still_names_an_uninitialized_explicit_path_and_how_to_initialize_it() {
    let tmp = TempDir::new("cli-run-index");
    let options = IndexOptions { path: Some(tmp.path.to_string_lossy().into_owned()), quiet: true, ..IndexOptions::default() };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let status = run_index(&tmp.path, &options, false, &ServeEnv::default(), &ASCII_GLYPHS, &mut Cursor::new(""), &mut out, &mut err).unwrap();
    assert_eq!(status, 1);
    assert!(String::from_utf8(err).unwrap().contains("not initialized in"));
    assert!(String::from_utf8(out).unwrap().contains(&format!("Run \"{PROGRAM_NAME} init\" first")));
    assert!(!tmp.join(DEFAULT_INDEX_DIR).exists());
}
