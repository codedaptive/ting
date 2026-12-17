// codechi:test zit
// clack 1.3.0 output, piped
use super::{clack_log, ClackLevel, Glyphs, ANSI_COLORS, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn clack_log_success_matches_capture() {
    let mut out = Vec::new();
    clack_log(ClackLevel::Success, "Initialized in /x", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n◆  Initialized in /x\n".as_bytes());
}

#[test]
fn clack_log_info_matches_capture() {
    let mut out = Vec::new();
    clack_log(ClackLevel::Info, "a", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n●  a\n".as_bytes());
}

#[test]
fn clack_log_warn_matches_capture() {
    let mut out = Vec::new();
    clack_log(ClackLevel::Warn, "w", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n▲  w\n".as_bytes());
}

#[test]
fn clack_log_error_matches_capture() {
    let mut out = Vec::new();
    clack_log(ClackLevel::Error, "e", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n■  e\n".as_bytes());
}

#[test]
fn clack_log_message_matches_capture() {
    let mut out = Vec::new();
    clack_log(ClackLevel::Message, "m", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n│  m\n".as_bytes());
}

#[test]
fn clack_log_multiline_matches_capture() {
    let mut out = Vec::new();
    clack_log(ClackLevel::Info, "a\nb", &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "|\n•  a\n|  b\n".as_bytes());
}

#[test]
fn clack_log_color_matches_capture_with_palette_reset() {
    let mut out = Vec::new();
    let glyphs = Glyphs { colors: ANSI_COLORS, ..UNICODE_GLYPHS };
    clack_log(ClackLevel::Info, "a\nb", &glyphs, &mut out).unwrap();
    assert_eq!(out, "\x1b[90m│\x1b[0m\n\x1b[34m●\x1b[0m  a\n\x1b[90m│\x1b[0m  b\n".as_bytes());
}
