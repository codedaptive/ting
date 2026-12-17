// codechi:test zit
use super::jsx_lexer::JsxLexer;

#[test]
fn moves_on_where_an_expression_can_start() {
    // 4fdda779 jsx-code.ts:386-388: `this.i = i + 1; this.exprEnd = false; this.afterDot = false`.
    let mut lexer = JsxLexer::new("a.=");
    lexer.expr_end = true;
    lexer.after_dot = true;
    lexer.starts_expression(3);
    assert_eq!(lexer.i, 3);
    assert!(!lexer.expr_end);
    assert!(!lexer.after_dot);
}
