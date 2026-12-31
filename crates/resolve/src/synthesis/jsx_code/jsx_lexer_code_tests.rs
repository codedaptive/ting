// codechi:test zit
use std::collections::BTreeSet;

use super::frame::Frame;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

/// One `code` step at `i`.
fn step(src: &str, i: usize, expr_end: bool) -> (JsxLexer, bool) {
    let mut lexer = JsxLexer::new(src);
    lexer.i = i;
    lexer.expr_end = expr_end;
    let c = lexer.c(i);
    let ok = lexer.code(c);
    (lexer, ok)
}

#[test]
fn a_string_is_blanked_inside_its_quotes_and_ends_an_expression() {
    // 4fdda779 jsx-code.ts:290-297
    let (lexer, ok) = step("'ab' <", 0, false);
    assert!(ok);
    assert_eq!(lexer.blanks, vec![1, 3]);
    assert_eq!(lexer.i, 4);
    assert!(lexer.expr_end);
}

#[test]
fn an_unclosed_string_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:292
    assert!(!step("'ab\n'", 0, false).1);
}

#[test]
fn a_backtick_opens_a_template_and_a_brace_counts() {
    // 4fdda779 jsx-code.ts:299-303, 317-322
    let (mut lexer, ok) = step("`a`", 0, false);
    assert!(ok && lexer.top().mode == Mode::Template && lexer.i == 1);
    let (mut lexer, ok) = step("{", 0, true);
    assert!(ok && lexer.top().braces == 1 && !lexer.expr_end);
}

#[test]
fn a_keyword_lets_an_expression_start_unless_after_a_dot() {
    // 4fdda779 jsx-code.ts:338-344: `return` starts one; `x1` ends one; `.return` is a property and ends one.
    let (lexer, _) = step("return <A/>", 0, true);
    assert_eq!(lexer.i, 6);
    assert!(!lexer.expr_end);
    let (lexer, _) = step("x1 ", 0, false);
    assert_eq!(lexer.i, 2);
    assert!(lexer.expr_end);
    let mut lexer = JsxLexer::new("return");
    lexer.after_dot = true;
    assert!(lexer.code(114));
    assert!(lexer.expr_end && !lexer.after_dot);
}

#[test]
fn a_lt_where_an_expression_starts_opens_an_element_and_a_root() {
    // 4fdda779 jsx-code.ts:306-308
    let (mut lexer, ok) = step("<A/>", 0, false);
    assert!(ok);
    assert_eq!(lexer.roots.len(), 1);
    assert_eq!((lexer.roots[0].at, lexer.roots[0].depth), (0, 1));
    assert!(lexer.top().mode == Mode::Tag);
    assert_eq!(lexer.i, 2);
}

#[test]
fn a_lt_after_an_expression_is_an_operator() {
    // 4fdda779 jsx-code.ts:312-315: `<` moves one, `<=` and `<<` two.
    let (lexer, _) = step("a<b", 1, true);
    assert!(lexer.i == 2 && lexer.roots.is_empty() && !lexer.expr_end);
    assert_eq!(step("a<=b", 1, true).0.i, 3);
    assert_eq!(step("a<<b", 1, true).0.i, 3);
}

#[test]
fn a_lt_already_reread_is_an_operator() {
    // 4fdda779 jsx-code.ts:306: `!this.operators.has(i)`.
    let mut lexer = JsxLexer::new("<A/>");
    lexer.operators.insert(0);
    assert!(lexer.code(60));
    assert!(lexer.i == 1 && lexer.roots.is_empty());
}

#[test]
fn a_type_parameter_list_is_reread_as_an_operator() {
    // 4fdda779 jsx-code.ts:308: openElement fails, so reread puts i back on the `<` and marks it.
    let (lexer, ok) = step("<T extends X>(x) => x", 0, false);
    assert!(ok);
    assert_eq!(lexer.i, 0);
    assert_eq!(lexer.operators, BTreeSet::from([0]));
    assert_eq!(lexer.stack.len(), 1);
}

#[test]
fn a_closing_tag_among_code_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:311
    assert!(!step("</A>", 0, false).1);
}

#[test]
fn a_close_brace_closes_this_frames_brace_or_leaves_the_frame() {
    // 4fdda779 jsx-code.ts:324-336
    let mut lexer = JsxLexer::new("}");
    lexer.top().braces = 1;
    assert!(lexer.code(125));
    assert!(lexer.top().braces == 0 && lexer.i == 1);

    assert!(!step("}", 0, false).1);

    let mut lexer = JsxLexer::new("}");
    lexer.stack.push(Frame::new(Mode::Tag, (0, 0)));
    lexer.code_frame();
    assert!(lexer.code(125));
    assert_eq!(lexer.stack.len(), 2);
    assert_eq!(lexer.i, 1);
}

#[test]
fn space_moves_one() {
    // 4fdda779 jsx-code.ts:250-253
    let (lexer, ok) = step(" x", 0, true);
    assert!(ok && lexer.i == 1 && lexer.expr_end);
}
