// codechi:test zit
//! `Lexer::in_string` advances one string-scanning step.

use super::lexer::Lexer;

// Fork dart-local-scope.ts:554-559: the matching closing delimiter ends the string without blanking it.
#[test]
fn zut_closing_triple_quote_ends_string() {
    let mut lexer = Lexer { source: "'''x", out: b"'''x".to_vec(), quote: Some(b"'''"), raw: false, suspended: vec![] };
    assert_eq!(lexer.in_string(0, b"'''"), 3);
    assert_eq!(lexer.out, b"'''x");
    assert_eq!(lexer.quote, None);
}

// Fork dart-local-scope.ts:561-565: an escape blanks both bytes and advances past them.
#[test]
fn zut_escape_blanks_two_bytes() {
    let mut lexer = Lexer { source: "\\nx", out: b"\\nx".to_vec(), quote: Some(b"'"), raw: false, suspended: vec![] };
    assert_eq!(lexer.in_string(0, b"'"), 2);
    assert_eq!(lexer.out, b"  x");
    assert_eq!(lexer.quote, Some(&b"'"[..]));
}

// Fork dart-local-scope.ts:566-572: interpolation suspends the quote and blanks its opening delimiter.
#[test]
fn zut_interpolation_suspends_string() {
    let mut lexer = Lexer { source: "${x", out: b"${x".to_vec(), quote: Some(b"\""), raw: false, suspended: vec![] };
    assert_eq!(lexer.in_string(0, b"\""), 2);
    assert_eq!(lexer.out, b"  x");
    assert_eq!(lexer.quote, None);
    assert_eq!(lexer.suspended, vec![(&b"\""[..], 0)]);
}

// Fork dart-local-scope.ts:566-580: a raw string treats the interpolation opener as text.
#[test]
fn zut_raw_dollar_is_text() {
    let mut lexer = Lexer { source: "${x", out: b"${x".to_vec(), quote: Some(b"'"), raw: true, suspended: vec![] };
    assert_eq!(lexer.in_string(0, b"'"), 1);
    assert_eq!(lexer.out, b" {x");
    assert_eq!(lexer.quote, Some(&b"'"[..]));
    assert!(lexer.suspended.is_empty());
}
