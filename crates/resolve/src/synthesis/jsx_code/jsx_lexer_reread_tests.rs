// codechi:test zit
use super::frame::Frame;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;
use super::root::Root;

fn with_root(rereads: u32) -> JsxLexer {
    let mut lexer = JsxLexer::new("x <A 'y' z");
    lexer.stack.push(Frame::new(Mode::Tag, (3, 4)));
    lexer.blanks = vec![6, 7];
    lexer.operators.extend([1, 5]);
    lexer.roots.push(Root {
        at: 2,
        depth: 1,
        blanks: 0,
    });
    lexer.rereads = rereads;
    lexer.expr_end = true;
    lexer
}

#[test]
fn undoes_back_to_the_innermost_root() {
    // 4fdda779 jsx-code.ts:196-203: stack and blanks cut back, operators after the root dropped, the root's `<`
    // marked an operator, i back at it.
    let mut lexer = with_root(0);
    assert!(lexer.reread());
    assert_eq!(lexer.stack.len(), 1);
    assert!(lexer.blanks.is_empty());
    assert_eq!(lexer.operators.iter().copied().collect::<Vec<_>>(), vec![1, 2]);
    assert_eq!(lexer.i, 2);
    assert!(!lexer.expr_end);
    assert!(lexer.roots.is_empty());
    assert_eq!(lexer.rereads, 1);
}

#[test]
fn false_without_a_root() {
    // 4fdda779 jsx-code.ts:195: `!root`.
    assert!(!JsxLexer::new("x").reread());
}

#[test]
fn false_past_sixty_four_rereads() {
    // 4fdda779 jsx-code.ts:56, 195: the 65th reread gives up; the 64th still reads.
    assert!(!with_root(64).reread());
    assert!(with_root(63).reread());
}
