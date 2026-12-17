// codechi:test zit
use super::jsx_lexer::JsxLexer;

#[test]
fn reads_to_the_end_and_blanks_the_marked_ranges() {
    // 4fdda779 jsx-code.ts:161-175: `/* x */` (7 chars) becomes 7 spaces.
    assert_eq!(JsxLexer::new("a /* x */ b").read().as_deref(), Some("a         b"));
}

#[test]
fn an_element_left_open_is_read_again_as_an_operator() {
    // 4fdda779 jsx-code.ts:172-173, 193-204: `<A>` stays open to the end, so its `<` is reread as an operator;
    // read as code, `// c` is a comment and is blanked.
    assert_eq!(JsxLexer::new("f(<A>) // c").read().as_deref(), Some("f(<A>)     "));
}

#[test]
fn none_when_braces_do_not_balance() {
    // 4fdda779 jsx-code.ts:172-173: braces left open and no element to reread; 332: a `}` with none open.
    assert_eq!(JsxLexer::new("{").read(), None);
    assert_eq!(JsxLexer::new("}").read(), None);
}
