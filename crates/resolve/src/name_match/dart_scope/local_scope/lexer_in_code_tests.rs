// codechi:test zit
//! `Lexer::in_code` advances over code, comments and string openers.

use super::lexer::Lexer;

// Fork dart-local-scope.ts:584-589: a line comment ends before the newline.
#[test]
fn zut_line_comment_stops_before_newline() {
    let mut lexer = Lexer { source: "// hi\nx", out: b"// hi\nx".to_vec(), quote: None, raw: false, suspended: vec![] };
    assert_eq!(lexer.in_code(0), 5);
    assert_eq!(lexer.out, b"     \nx");
    assert_eq!(lexer.quote, None);
}

// Fork dart-local-scope.ts:590-606: nested block comments end at the outer closing delimiter.
#[test]
fn zut_nested_block_comment_is_blanked_through_outer_close() {
    let mut lexer = Lexer { source: "/*a/*b*/c*/x", out: b"/*a/*b*/c*/x".to_vec(), quote: None, raw: false, suspended: vec![] };
    assert_eq!(lexer.in_code(0), 11);
    assert_eq!(lexer.out, b"           x");
}

// Fork dart-local-scope.ts:621-625: a standalone r prefix makes a triple-quoted string raw.
#[test]
fn zut_raw_triple_quote_opens_string() {
    let mut lexer = Lexer { source: "r'''x", out: b"r'''x".to_vec(), quote: None, raw: false, suspended: vec![] };
    assert_eq!(lexer.in_code(1), 4);
    assert_eq!(lexer.out, b"r'''x");
    assert_eq!(lexer.quote, Some(&b"'''"[..]));
    assert!(lexer.raw);
}

// Fork dart-local-scope.ts:621-625: an r within a word is not a raw-string prefix.
#[test]
fn zut_word_before_quote_is_not_a_raw_prefix() {
    let mut lexer = Lexer { source: "ar'x", out: b"ar'x".to_vec(), quote: None, raw: true, suspended: vec![] };
    assert_eq!(lexer.in_code(2), 3);
    assert_eq!(lexer.quote, Some(&b"'"[..]));
    assert!(!lexer.raw);
}
