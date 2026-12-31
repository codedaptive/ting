// codechi:test zit
use super::jsx_lexer::JsxLexer;

fn slash(src: &str, expr_end: bool) -> (JsxLexer, bool) {
    let mut lexer = JsxLexer::new(src);
    lexer.expr_end = expr_end;
    let ok = lexer.code_slash();
    (lexer, ok)
}

#[test]
fn a_line_comment_is_blanked_to_the_line_end() {
    // 4fdda779 jsx-code.ts:256-260
    let (lexer, ok) = slash("// x\ny", false);
    assert!(ok);
    assert_eq!(lexer.blanks, vec![0, 4]);
    assert_eq!(lexer.i, 4);
}

#[test]
fn a_block_comment_is_blanked_through_its_close() {
    // 4fdda779 jsx-code.ts:262-267
    let (lexer, ok) = slash("/* a */b", true);
    assert!(ok);
    assert_eq!(lexer.blanks, vec![0, 7]);
    assert_eq!(lexer.i, 7);
    assert!(lexer.expr_end);
}

#[test]
fn an_unclosed_block_comment_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:264
    assert!(!slash("/* a", false).1);
}

#[test]
fn after_an_expression_a_slash_divides() {
    // 4fdda779 jsx-code.ts:269-275
    let (lexer, ok) = slash("/ 2", true);
    assert!(ok && lexer.i == 1 && !lexer.expr_end && lexer.blanks.is_empty());
}

#[test]
fn a_self_closing_end_among_code_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:271
    assert!(!slash("/>", true).1);
}

#[test]
fn a_regex_is_blanked_between_its_slashes_with_its_flags_read() {
    // 4fdda779 jsx-code.ts:277-288: `/ab/gi;` blanks 1..3, i after the flags at 6.
    let (lexer, ok) = slash("/ab/gi;", false);
    assert!(ok);
    assert_eq!(lexer.blanks, vec![1, 3]);
    assert_eq!(lexer.i, 6);
    assert!(lexer.expr_end);
}

#[test]
fn a_regex_that_does_not_close_moves_one() {
    // 4fdda779 jsx-code.ts:278-281
    let (lexer, ok) = slash("/ab", false);
    assert!(ok && lexer.i == 1 && lexer.blanks.is_empty() && !lexer.expr_end);
}
