// codechi:test rit
use super::run_uninit;
use crate::index_support::IndexOptions;
use crate::initialized;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;
use ::store::location::DEFAULT_INDEX_DIR;
use std::io::Cursor;

#[test]
fn rit_ansi_uninitialized_warning_colors_only_the_glyph() {
    let tmp = TempDir::new("cli-uninit-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    assert_eq!(run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Cursor::new(""), &mut out, &mut Vec::new()).unwrap(), 0);
    assert_eq!(String::from_utf8(out).unwrap(), format!("\x1b[33m⚠\x1b[0m Ting is not initialized in {}\n", tmp.path.display()));
}

#[test]
fn rit_ansi_confirmation_colors_the_entire_prompt() {
    let tmp = TempDir::new("cli-uninit-prompt-ansi");
    initialized(&tmp);
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Cursor::new("n\n"), &mut out, &mut Vec::new()).unwrap();
    assert!(String::from_utf8(out).unwrap().starts_with("\x1b[33m⚠ This will permanently delete all Ting data. Continue? (y/N) \x1b[0m"));
}

#[test]
fn rit_ansi_cancelled_colors_info_glyph() {
    let tmp = TempDir::new("cli-uninit-cancel-ansi");
    initialized(&tmp);
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Cursor::new("n\n"), &mut out, &mut Vec::new()).unwrap();
    assert!(String::from_utf8(out).unwrap().ends_with("\x1b[34mℹ\x1b[0m Cancelled\n"));
}

#[test]
fn rit_uninitialized_uninit_is_a_successful_no_op_without_reading_confirmation() {
    let tmp = TempDir::new("cli-uninit-missing"); let mut out = Vec::new();
    assert_eq!(run_uninit(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &ASCII_GLYPHS,
        &mut Cursor::new("y\n"), &mut out, &mut Vec::new()).unwrap(), 0);
    assert!(String::from_utf8(out).unwrap().contains("Ting is not initialized in"));
    assert!(!tmp.join(DEFAULT_INDEX_DIR).exists());
}
