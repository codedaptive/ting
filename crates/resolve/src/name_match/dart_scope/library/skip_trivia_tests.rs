// codechi:test zut
//! Fork `dart-libraries.ts:82-110`: `skipTrivia`.

use super::skip_trivia::skip_trivia;

#[test]
fn dart_skips_whitespace_and_line_comments() {
    assert_eq!(skip_trivia("  // note\n\timport", 0), 11);
}

#[test]
fn dart_block_comments_nest() {
    assert_eq!(skip_trivia("/* a /* b */ c */x", 0), 17);
}

#[test]
fn dart_an_unclosed_block_comment_runs_to_the_end() {
    assert_eq!(skip_trivia("/* open", 0), 7);
}

#[test]
fn dart_skips_a_byte_order_mark() {
    assert_eq!(skip_trivia("\u{feff}x", 0), 3);
}

#[test]
fn dart_stops_at_code() {
    assert_eq!(skip_trivia("import", 0), 0);
}
