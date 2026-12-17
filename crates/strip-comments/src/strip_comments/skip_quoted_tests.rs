// codechi:test zut
//! Stepping past a quoted literal.

use super::skip_quoted::skip_quoted;

#[test]
fn after_the_closing_quote() {
    assert_eq!(skip_quoted(b"\"ab\" x", 0, b'"', true), 4);
}

#[test]
fn a_backslash_skips_the_next_byte() {
    assert_eq!(skip_quoted(b"\"a\\\"b\" x", 0, b'"', true), 6);
}

#[test]
fn a_newline_ends_a_literal_only_when_asked() {
    assert_eq!(skip_quoted(b"\"ab\ncd\"", 0, b'"', true), 3);
    assert_eq!(skip_quoted(b"\"ab\ncd\"", 0, b'"', false), 7);
}

#[test]
fn unclosed_runs_to_the_end_and_a_trailing_backslash_is_just_a_byte() {
    assert_eq!(skip_quoted(b"\"abc", 0, b'"', false), 4);
    assert_eq!(skip_quoted(b"\"\\", 0, b'"', true), 2);
}
