use resolve_dart_blocks::*;
use resolve_dart_lexer::token_before;

#[test]
fn group_positions() {
    let b = Brackets {
        at: vec![0, 2, 4], partner: vec![None, Some(2), Some(1)], parent: vec![None, Some(0), Some(0)],
    };
    let text = b"{f(x);";
    assert_eq!(b.first_from(2), 1);
    assert_eq!(b.first_from(5), 3);
    assert_eq!(b.index_at(1), None);
    assert_eq!(b.index_at(4), Some(2));
    assert_eq!(b.innermost(text, 0), None);
    assert_eq!(b.innermost(text, 3), Some(1));
    assert_eq!(b.innermost(text, 5), Some(0));
    assert_eq!(block_end(text, &b, 0), text.len());
    assert_eq!(block_end(text, &b, 1), 4);
    assert_eq!(enclosing_block(text, &b, 3), None);
    assert_eq!(enclosing_block(text, &b, 5), Some(0));
    assert!(!is_type_body(text, 0));
    let class = b"sealed class A {";
    let at = class.len() - 1;
    assert!(is_type_body(class, at));
    let body = Brackets { at: vec![at], parent: vec![None], partner: vec![None] };
    assert_eq!(enclosing_block(class, &body, at + 1), None);
}

#[test]
fn expression_boundaries() {
    let pair = Brackets { at: vec![1, 5], partner: vec![Some(1), Some(0)], parent: vec![None; 2] };
    assert_eq!(end_of_statement(b"f(a,b),c;", &pair, 0, true), 6);
    assert_eq!(end_of_statement(b"f(a,b),c;", &pair, 0, false), 8);
    assert_eq!(end_of_constructor(b"X{abc};", &pair, 0), 5);
    assert_eq!(end_of_constructor(b"={abc};", &pair, 0), 6);
    let open = Brackets { at: vec![1], partner: vec![None], parent: vec![None] };
    assert_eq!(end_of_statement(b"f(;", &open, 0, false), 3);
    assert_eq!(end_of_constructor(b"f(;", &open, 0), 3);
    for (code, expected) in [("const Foo.named", true), ("c ? Foo", false), ("if", false), ("", false)] {
        assert_eq!(is_constructor_head(code.as_bytes(), token_before(code.as_bytes(), code.len())), expected);
    }
}

#[test]
fn arguments() {
    assert!(split_parameters(b" , ").is_empty());
    assert_eq!(split_parameters(b"x,{y,z}"), [b"x", b"y", b"z"]);
    assert_eq!(split_parameters(b"f(x,y),[z"), [b"f(x,y)".as_slice(), b"z"]);
}
