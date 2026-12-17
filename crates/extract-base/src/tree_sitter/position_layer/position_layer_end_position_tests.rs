// codechi:test zit
//! Tests for `PositionLayer::end_position` on a UTF-16 parse.

use super::utf16_parse_fixture::{first_of_kind, parse_utf16};
use ::tree_sitter::Point;

#[test]
fn utf16_string_literal_ends_at_its_utf8_column_on_row_zero() {
    let (tree, layer) = parse_utf16();
    let literal = first_of_kind(tree.root_node(), "string_literal").unwrap();
    assert_eq!(literal.end_position(), Point::new(0, 42));
    assert_eq!(layer.end_position(literal), Point::new(0, 24));
}

#[test]
fn utf16_function_ends_at_its_utf8_column_on_row_one() {
    let (tree, layer) = parse_utf16();
    let function = first_of_kind(tree.root_node(), "function_item").unwrap();
    assert_eq!(function.end_position(), Point::new(1, 18));
    assert_eq!(layer.end_position(function), Point::new(1, 9));
}
