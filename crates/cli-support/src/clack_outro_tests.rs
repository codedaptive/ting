// codechi:test zit
// clack 1.3.0 output, piped
use super::{clack_outro, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn clack_outro_done_matches_capture() {
    let mut out = Vec::new();
    clack_outro("Done", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n└  Done\n\n".as_bytes());
}

#[test]
fn clack_outro_empty_preserves_two_spaces() {
    let mut out = Vec::new();
    clack_outro("", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "│\n└  \n\n".as_bytes());
}

#[test]
fn clack_outro_ascii_done_matches_capture() {
    let mut out = Vec::new();
    clack_outro("Done", &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "|\n—  Done\n\n".as_bytes());
}
