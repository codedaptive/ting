// codechi:test zit
use super::jsx_lexer::JsxLexer;

#[test]
fn moves_on_with_the_expression_ended() {
    // 4fdda779 jsx-code.ts:368-370: `this.i = i + 1; this.exprEnd = true; this.afterDot = false`.
    let mut lexer = JsxLexer::new("a.)");
    lexer.after_dot = true;
    lexer.ends_expression(3);
    assert_eq!(lexer.i, 3);
    assert!(lexer.expr_end);
    assert!(!lexer.after_dot);
}
