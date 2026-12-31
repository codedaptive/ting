// codechi:test rit
use super::run_sync;
use crate::index_support::IndexOptions;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;

#[test]
fn rit_ansi_uninitialized_sync_colors_error_glyph() {
    let tmp = TempDir::new("cli-sync-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut err = Vec::new();
    assert_eq!(run_sync(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Vec::new(), &mut err).unwrap(), 1);
    assert_eq!(String::from_utf8(err).unwrap(), format!("\x1b[31m✗\x1b[0m Ting not initialized in {}\n", tmp.path.display()));
}

#[test]
fn rit_quiet_uninitialized_sync_fails_silently_and_normal_sync_names_the_project() {
    let tmp = TempDir::new("cli-sync-missing");
    for quiet in [false, true] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_sync(&tmp.path, &IndexOptions { quiet, ..IndexOptions::default() }, &ServeEnv::default(), &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        assert_eq!(status, 1); assert!(out.is_empty());
        assert_eq!(err.is_empty(), quiet);
    }
}
