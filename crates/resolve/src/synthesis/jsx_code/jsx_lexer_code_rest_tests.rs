// codechi:test zit
use super::jsx_lexer::JsxLexer;

/// One `code_rest` step at `i`.
fn rest(src: &str, i: usize, expr_end: bool) -> JsxLexer {
    let mut lexer = JsxLexer::new(src);
    lexer.i = i;
    lexer.expr_end = expr_end;
    let c = lexer.c(i);
    assert!(lexer.code_rest(c));
    lexer
}

#[test]
fn a_number_is_read_whole_and_ends_an_expression() {
    // 4fdda779 jsx-code.ts:347-353: `12.5e3` runs to the `;` at 6; `.5` to 2.
    let lexer = rest("12.5e3;", 0, false);
    assert!(lexer.i == 6 && lexer.expr_end);
    assert_eq!(rest(".5)", 0, false).i, 2);
}

#[test]
fn a_dot_marks_a_property_and_a_spread_starts_an_expression() {
    // 4fdda779 jsx-code.ts:355-365
    let lexer = rest(".x", 0, true);
    assert!(lexer.i == 1 && lexer.after_dot && !lexer.expr_end);
    let lexer = rest("...x", 0, true);
    assert!(lexer.i == 3 && !lexer.after_dot && !lexer.expr_end);
}

#[test]
fn a_closing_paren_or_bracket_ends_an_expression() {
    // 4fdda779 jsx-code.ts:367-371
    assert!(rest(")", 0, false).expr_end);
    assert!(rest("]", 0, false).expr_end);
}

#[test]
fn increments_and_a_non_null_assertion_keep_the_expression() {
    // 4fdda779 jsx-code.ts:373-381: `++` moves two, `x!` one, neither changes exprEnd; `!=` is an operator.
    let lexer = rest("++", 0, true);
    assert!(lexer.i == 2 && lexer.expr_end);
    let lexer = rest("--", 0, false);
    assert!(lexer.i == 2 && !lexer.expr_end);
    let lexer = rest("!x", 0, true);
    assert!(lexer.i == 1 && lexer.expr_end);
    let lexer = rest("!=", 0, true);
    assert!(lexer.i == 1 && !lexer.expr_end);
}

#[test]
fn a_hashbang_on_the_first_char_is_skipped_to_the_line_end() {
    // 4fdda779 jsx-code.ts:382-385: `#!/usr/bin/env node` is 19 chars; elsewhere `#` is an operator.
    assert_eq!(rest("#!/usr/bin/env node\nx", 0, false).i, 19);
    assert_eq!(rest("a#!", 1, true).i, 2);
}

#[test]
fn other_punctuation_starts_an_expression() {
    // 4fdda779 jsx-code.ts:386-388
    let lexer = rest("=", 0, true);
    assert!(lexer.i == 1 && !lexer.expr_end);
}
