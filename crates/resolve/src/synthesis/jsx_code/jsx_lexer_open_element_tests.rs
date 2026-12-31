// codechi:test zit
use super::jsx_lexer::JsxLexer;
use super::mode::Mode;

#[test]
fn a_fragment_opens_its_children() {
    // 4fdda779 jsx-code.ts:209-212
    let mut lexer = JsxLexer::new("<>");
    assert!(lexer.open_element(0));
    assert!(lexer.top().mode == Mode::Children);
    assert_eq!(lexer.i, 2);
}

#[test]
fn a_named_element_opens_its_tag_after_the_name() {
    // 4fdda779 jsx-code.ts:214-215, 231-232: name `A` at 1..2, i at its end.
    let mut lexer = JsxLexer::new("<A b>");
    assert!(lexer.open_element(0));
    assert!(lexer.top().mode == Mode::Tag);
    assert_eq!(lexer.top().name, (1, 2));
    assert_eq!(lexer.i, 2);
}

#[test]
fn a_generic_arrows_type_parameter_is_no_element() {
    // 4fdda779 jsx-code.ts:216-218: `<T extends X>` fails; `extendsX` is an attribute name.
    let mut lexer = JsxLexer::new("<T extends X>(x) => x");
    assert!(!lexer.open_element(0));
    assert_eq!(lexer.stack.len(), 1);
    let mut lexer = JsxLexer::new("<A extendsX>");
    assert!(lexer.open_element(0));
    assert_eq!(lexer.i, 2);
}

#[test]
fn type_arguments_are_read_past_their_closing_angle() {
    // 4fdda779 jsx-code.ts:219-230: `<Select<Option> a>` keeps name `Select` (1..7); i after the `>` at 14.
    let mut lexer = JsxLexer::new("<Select<Option> a>");
    assert!(lexer.open_element(0));
    assert_eq!(lexer.top().name, (1, 7));
    assert_eq!(lexer.i, 15);
}

#[test]
fn unclosed_type_arguments_are_no_element() {
    // 4fdda779 jsx-code.ts:228
    let mut lexer = JsxLexer::new("<A<B c");
    assert!(!lexer.open_element(0));
    assert_eq!(lexer.stack.len(), 1);
}
