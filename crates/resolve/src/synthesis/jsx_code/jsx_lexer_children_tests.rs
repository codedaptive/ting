// codechi:test zit
use super::frame::Frame;
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

/// One `children` step at `i`, among the children of the element named at 1..2.
fn step(src: &str, i: usize) -> (JsxLexer, bool) {
    let mut lexer = JsxLexer::new(src);
    lexer.stack.push(Frame::new(Mode::Children, (1, 2)));
    lexer.i = i;
    let c = lexer.c(i);
    let ok = lexer.children(c);
    (lexer, ok)
}

#[test]
fn a_brace_opens_code() {
    // 4fdda779 jsx-code.ts:493-496
    let (mut lexer, ok) = step("<A>{x}", 3);
    assert!(ok && lexer.top().mode == Mode::Code && lexer.i == 4);
}

#[test]
fn a_closing_tag_with_the_elements_name_closes_it() {
    // 4fdda779 jsx-code.ts:500-507: spaces around the name are allowed.
    let (lexer, ok) = step("<A>x</A>", 4);
    assert!(ok && lexer.stack.len() == 1 && lexer.i == 8 && lexer.expr_end);
    let (lexer, ok) = step("<A>x</ A >", 4);
    assert!(ok && lexer.stack.len() == 1 && lexer.i == 10);
}

#[test]
fn a_closing_tag_with_another_name_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:504
    assert!(!step("<A>x</B>", 4).1);
    assert!(!step("<A>x</A", 4).1);
}

#[test]
fn a_child_element_opens() {
    // 4fdda779 jsx-code.ts:509: `<B/>` opens `B` at 4..5.
    let (mut lexer, ok) = step("<A><B/>", 3);
    assert!(ok && lexer.top().mode == Mode::Tag);
    assert_eq!(lexer.top().name, (4, 5));
}

#[test]
fn a_lt_that_opens_nothing_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:510
    assert!(!step("<A><1", 3).1);
}

#[test]
fn a_gt_or_close_brace_in_text_gives_up_without_a_root() {
    // 4fdda779 jsx-code.ts:512-513
    assert!(!step("<A>>", 3).1);
    assert!(!step("<A>}", 3).1);
}

#[test]
fn text_runs_to_a_brace_tag_or_the_end() {
    // 4fdda779 jsx-code.ts:514-516: quotes and slashes are text.
    assert_eq!(step("<A>it's/{x}", 3).0.i, 8);
    assert_eq!(step("<A>ab<c", 3).0.i, 5);
    assert_eq!(step("<A>ab", 3).0.i, 5);
}
