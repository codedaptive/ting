// codechi:test zit
//! `enclosing_block` finds the statement block around an offset.

use super::enclosing_block::enclosing_block;
use super::match_brackets::match_brackets;

// Fork dart-local-scope.ts:388-392: a function body holds statements.
#[test]
fn zit_function_body_is_the_enclosing_block() {
    let code = b"void f() {\n  x;\n}";
    let b = match_brackets(code);
    assert_eq!(enclosing_block(code, &b, 13), Some(2));
}

// Fork dart-local-scope.ts:388-392: a class body does not, and the top of the file has none.
#[test]
fn zit_class_body_and_top_level_have_none() {
    let class = b"class C {\n  x;\n}";
    assert_eq!(enclosing_block(class, &match_brackets(class), 12), None);
    let code = b"void f() {\n  x;\n}";
    assert_eq!(enclosing_block(code, &match_brackets(code), 5), None);
}
