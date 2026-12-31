// codechi:test zit
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

#[test]
fn pushes_a_code_frame_where_an_expression_can_start() {
    // 4fdda779 jsx-code.ts:182-186
    let mut lexer = JsxLexer::new("{x}");
    lexer.expr_end = true;
    lexer.after_dot = true;
    lexer.code_frame();
    assert_eq!(lexer.stack.len(), 2);
    assert!(lexer.stack[1].mode == Mode::Code);
    assert_eq!(lexer.stack[1].braces, 0);
    assert!(!lexer.expr_end && !lexer.after_dot);
}
