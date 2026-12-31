// codechi:test zit
use super::frame::Frame;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

/// A lexer inside a template, at `i`.
fn in_template(src: &str, i: usize) -> JsxLexer {
    let mut lexer = JsxLexer::new(src);
    lexer.stack.push(Frame::new(Mode::Template, (0, 0)));
    lexer.i = i;
    lexer
}

#[test]
fn a_backtick_closes_the_template_and_ends_an_expression() {
    // 4fdda779 jsx-code.ts:396-401
    let mut lexer = in_template("`", 0);
    assert!(lexer.template(96));
    assert!(lexer.stack.len() == 1 && lexer.i == 1 && lexer.expr_end);
}

#[test]
fn an_escape_blanks_two_chars() {
    // 4fdda779 jsx-code.ts:403-406: `\`` is text, not the close.
    let mut lexer = in_template("\\`x", 0);
    assert!(lexer.template(92));
    assert_eq!(lexer.blanks, vec![0, 2]);
    assert_eq!(lexer.i, 2);
    assert_eq!(lexer.stack.len(), 2);
}

#[test]
fn a_substitution_opens_code() {
    // 4fdda779 jsx-code.ts:408-411
    let mut lexer = in_template("${x}", 0);
    assert!(lexer.template(36));
    assert_eq!(lexer.stack.len(), 3);
    assert!(lexer.top().mode == Mode::Code);
    assert_eq!(lexer.i, 2);
}

#[test]
fn text_is_blanked_up_to_a_backtick_backslash_or_dollar() {
    // 4fdda779 jsx-code.ts:413-416: `ab` blanks 0..2; then a `$` without `{` is text up to the backtick at 4.
    let mut lexer = in_template("ab$c`", 0);
    assert!(lexer.template(97));
    assert_eq!(lexer.i, 2);
    assert!(lexer.template(36));
    assert_eq!(lexer.blanks, vec![0, 2, 2, 4]);
    assert_eq!(lexer.i, 4);
}
