// codechi:test zit
//! `Lexer::blank` replaces bytes while preserving line endings.

use super::lexer::Lexer;

// Fork dart-local-scope.ts:545-547: only the requested range is blanked, preserving CR and LF.
#[test]
fn zut_blank_preserves_line_endings_and_bytes_outside_range() {
    let mut lexer = Lexer { source: "ab\r\ncd!", out: b"ab\r\ncd!".to_vec(), quote: None, raw: false, suspended: vec![] };
    lexer.blank(1, 6);
    assert_eq!(lexer.out, b"a \r\n  !");
}

// Fork dart-local-scope.ts:545-547: the upper bound is clipped to the source length.
#[test]
fn zut_blank_clips_the_end_of_the_range() {
    let mut lexer = Lexer { source: "abc", out: b"abc".to_vec(), quote: None, raw: false, suspended: vec![] };
    lexer.blank(1, 20);
    assert_eq!(lexer.out, b"a  ");
}
