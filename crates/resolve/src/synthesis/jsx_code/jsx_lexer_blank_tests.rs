// codechi:test zit
use super::jsx_lexer::JsxLexer;

#[test]
fn marks_a_range_as_a_start_and_end_pair() {
    // 4fdda779 jsx-code.ts:179
    let mut lexer = JsxLexer::new("abc");
    lexer.blank(1, 3);
    assert_eq!(lexer.blanks, vec![1, 3]);
}

#[test]
fn skips_an_empty_range() {
    // 4fdda779 jsx-code.ts:179: `if (to > from)`.
    let mut lexer = JsxLexer::new("abc");
    lexer.blank(2, 2);
    lexer.blank(2, 1);
    assert!(lexer.blanks.is_empty());
}

#[test]
fn cuts_an_end_past_the_text() {
    // 4fdda779 jsx-code.ts:179: `Math.min(to, this.n)`.
    let mut lexer = JsxLexer::new("abc");
    lexer.blank(0, 10);
    assert_eq!(lexer.blanks, vec![0, 3]);
}
