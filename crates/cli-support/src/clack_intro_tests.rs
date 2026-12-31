// codechi:test zit
// clack 1.3.0 output, piped
use super::{clack_intro, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn clack_intro_unicode_matches_capture() {
    let mut out = Vec::new();
    clack_intro("Initializing Ting", &UNICODE_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "┌  Initializing Ting\n".as_bytes());
}

#[test]
fn clack_intro_ascii_matches_capture() {
    let mut out = Vec::new();
    clack_intro("Initializing Ting", &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(out, "T  Initializing Ting\n".as_bytes());
}
