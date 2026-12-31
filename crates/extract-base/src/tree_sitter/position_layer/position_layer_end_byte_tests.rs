// codechi:test zit
//! Tests for `PositionLayer::end_byte` on a UTF-16 parse.

use super::utf16_parse_fixture::{first_of_kind, parse_utf16};

#[test]
fn utf16_function_ends_at_its_utf8_byte() {
    let (tree, layer) = parse_utf16();
    let function = first_of_kind(tree.root_node(), "function_item").unwrap();
    assert_eq!(function.end_byte(), 66);
    assert_eq!(layer.end_byte(function), 36);
}

#[test]
fn utf16_string_literal_ends_after_its_four_byte_emoji() {
    let (tree, layer) = parse_utf16();
    let literal = first_of_kind(tree.root_node(), "string_literal").unwrap();
    assert_eq!(literal.end_byte(), 42);
    assert_eq!(layer.end_byte(literal), 24);
}
