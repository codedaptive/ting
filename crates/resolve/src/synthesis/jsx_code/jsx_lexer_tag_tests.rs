// codechi:test zit
use super::frame::Frame;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

/// One `tag` step at 0, inside a tag frame on the file's code frame.
fn step(src: &str) -> (JsxLexer, bool) {
    let mut lexer = JsxLexer::new(src);
    lexer.stack.push(Frame::new(Mode::Tag, (0, 0)));
    let c = lexer.c(0);
    let ok = lexer.tag(c);
    (lexer, ok)
}

#[test]
fn a_gt_turns_the_tag_into_children() {
    // 4fdda779 jsx-code.ts:428-431
    let (mut lexer, ok) = step(">");
    assert!(ok && lexer.top().mode == Mode::Children && lexer.i == 1);
}

#[test]
fn a_self_closing_end_closes_the_element() {
    // 4fdda779 jsx-code.ts:435-438: back in code, so an expression has ended.
    let (lexer, ok) = step("/>");
    assert!(ok && lexer.stack.len() == 1 && lexer.i == 2 && lexer.expr_end);
}

#[test]
fn comments_in_a_tag_are_blanked() {
    // 4fdda779 jsx-code.ts:440-452
    let (lexer, ok) = step("// c\nx");
    assert!(ok && lexer.blanks == vec![0, 4] && lexer.i == 4);
    let (lexer, ok) = step("/* c */x");
    assert!(ok && lexer.blanks == vec![0, 7] && lexer.i == 7);
}

#[test]
fn an_unclosed_comment_or_stray_slash_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:454
    assert!(!step("/* c").1);
    assert!(!step("/x").1);
}

#[test]
fn a_spread_brace_opens_code() {
    // 4fdda779 jsx-code.ts:456-459
    let (mut lexer, ok) = step("{...p}");
    assert!(ok && lexer.top().mode == Mode::Code && lexer.i == 1);
}

#[test]
fn an_attribute_string_is_blanked_even_across_lines() {
    // 4fdda779 jsx-code.ts:470-476: no escapes; `a="x y"` and `a="x\ny"` both blank 3..6. A `\` does not escape
    // the quote: `a="x\"` closes at 5.
    let (lexer, ok) = step("a=\"x y\"");
    assert!(ok && lexer.blanks == vec![3, 6] && lexer.i == 7);
    let (lexer, ok) = step("a=\"x\ny\"");
    assert!(ok && lexer.blanks == vec![3, 6] && lexer.i == 7);
    let (lexer, ok) = step("a=\"x\\\"");
    assert!(ok && lexer.blanks == vec![3, 5] && lexer.i == 6);
}

#[test]
fn a_bare_attribute_moves_past_its_name() {
    // 4fdda779 jsx-code.ts:464-467
    let (lexer, ok) = step("disabled>");
    assert!(ok && lexer.i == 8 && lexer.blanks.is_empty());
}

#[test]
fn an_expression_value_opens_code() {
    // 4fdda779 jsx-code.ts:478-481: `a = {x}` opens code after the brace at 4.
    let (mut lexer, ok) = step("a = {x}");
    assert!(ok && lexer.top().mode == Mode::Code && lexer.i == 5);
}

#[test]
fn an_element_value_opens_the_element() {
    // 4fdda779 jsx-code.ts:483-484: `a=<B/>` opens `B` (3..4).
    let (mut lexer, ok) = step("a=<B/>");
    assert!(ok && lexer.top().mode == Mode::Tag);
    assert_eq!(lexer.top().name, (3, 4));
    assert_eq!(lexer.i, 4);
}

#[test]
fn anything_else_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:473, 486: an unclosed string, a number value, a char no attribute starts with.
    assert!(!step("a=\"x").1);
    assert!(!step("a=1").1);
    assert!(!step("@").1);
}
