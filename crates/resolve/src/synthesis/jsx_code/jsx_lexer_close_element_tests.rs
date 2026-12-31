// codechi:test zit
use super::frame::Frame;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;
use super::root::Root;

#[test]
fn closing_an_element_opened_among_code_ends_an_expression() {
    // 4fdda779 jsx-code.ts:238-243: back in code, the root is dropped and an expression has ended.
    let mut lexer = JsxLexer::new("<A/>");
    lexer.stack.push(Frame::new(Mode::Tag, (1, 2)));
    lexer.roots.push(Root {
        at: 0,
        depth: 1,
        blanks: 0,
    });
    lexer.close_element();
    assert_eq!(lexer.stack.len(), 1);
    assert!(lexer.roots.is_empty());
    assert!(lexer.expr_end);
}

#[test]
fn closing_a_child_element_returns_to_its_parents_children() {
    // 4fdda779 jsx-code.ts:239: not back in code, so the root stays and no expression ends.
    let mut lexer = JsxLexer::new("<A><B/></A>");
    lexer.stack.push(Frame::new(Mode::Children, (1, 2)));
    lexer.stack.push(Frame::new(Mode::Tag, (4, 5)));
    lexer.roots.push(Root {
        at: 0,
        depth: 1,
        blanks: 0,
    });
    lexer.close_element();
    assert_eq!(lexer.stack.len(), 2);
    assert!(lexer.top().mode == Mode::Children);
    assert_eq!(lexer.roots.len(), 1);
    assert!(!lexer.expr_end);
}
