// codechi:test zit
//! `Lexer::interpolation_brace` tracks nested braces and resumes the suspended string.

use super::lexer::Lexer;

// Fork dart-local-scope.ts:608-610: an opening brace increases the innermost interpolation depth.
#[test]
fn zut_open_brace_increases_innermost_depth() {
    let mut lexer = Lexer { source: "{", out: b"{".to_vec(), quote: None, raw: false, suspended: vec![(b"'", 2), (b"\"", 0)] };
    lexer.interpolation_brace(0);
    assert_eq!(lexer.suspended, vec![(&b"'"[..], 2), (&b"\""[..], 1)]);
    assert_eq!(lexer.out, b"{");
    assert_eq!(lexer.quote, None);
}

// Fork dart-local-scope.ts:608-611: a closing nested brace stays in code and decreases its depth.
#[test]
fn zut_nested_close_decreases_depth() {
    let mut lexer = Lexer { source: "}", out: b"}".to_vec(), quote: None, raw: false, suspended: vec![(b"'", 1)] };
    lexer.interpolation_brace(0);
    assert_eq!(lexer.suspended, vec![(&b"'"[..], 0)]);
    assert_eq!(lexer.out, b"}");
    assert_eq!(lexer.quote, None);
}

// Fork dart-local-scope.ts:612-617: the delimiter closes interpolation, blanks itself and resumes its quote.
#[test]
fn zut_outer_close_resumes_suspended_string() {
    let mut lexer = Lexer { source: "}x", out: b"}x".to_vec(), quote: None, raw: true, suspended: vec![(b"'", 2), (b"\"\"\"", 0)] };
    lexer.interpolation_brace(0);
    assert_eq!(lexer.out, b" x");
    assert_eq!(lexer.suspended, vec![(&b"'"[..], 2)]);
    assert_eq!(lexer.quote, Some(&b"\"\"\""[..]));
    assert!(!lexer.raw);
}
