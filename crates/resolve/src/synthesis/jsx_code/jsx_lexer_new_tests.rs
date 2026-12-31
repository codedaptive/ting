// codechi:test zit
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

#[test]
fn starts_at_zero_in_the_files_code_frame() {
    // 4fdda779 jsx-code.ts:141-151: one code frame, nothing blanked, i 0, no expression ended.
    let lexer = JsxLexer::new("a<b");
    assert_eq!(lexer.n, 3);
    assert_eq!(lexer.stack.len(), 1);
    assert!(lexer.stack[0].mode == Mode::Code);
    assert_eq!(lexer.stack[0].braces, 0);
    assert_eq!(lexer.i, 0);
    assert!(!lexer.expr_end && !lexer.after_dot);
    assert!(lexer.blanks.is_empty() && lexer.roots.is_empty() && lexer.operators.is_empty());
    assert_eq!(lexer.rereads, 0);
}

#[test]
fn counts_chars_not_bytes() {
    // 4fdda779 jsx-code.ts:154 counts units; 'é' is one unit and one char (two bytes).
    assert_eq!(JsxLexer::new("é<").n, 2);
}
