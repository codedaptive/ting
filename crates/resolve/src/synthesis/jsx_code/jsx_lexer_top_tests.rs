// codechi:test zit
use super::frame::Frame;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

#[test]
fn is_the_last_frame_and_writes_through() {
    // 4fdda779 jsx-code.ts:163: `this.stack[this.stack.length - 1]`, which `code` then changes (318).
    let mut lexer = JsxLexer::new("`");
    lexer.stack.push(Frame::new(Mode::Template, (0, 0)));
    assert!(lexer.top().mode == Mode::Template);
    lexer.top().braces = 2;
    assert_eq!(lexer.stack[1].braces, 2);
    assert_eq!(lexer.stack[0].braces, 0);
}
