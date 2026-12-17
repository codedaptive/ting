// codechi:test zit
//! Tests for `PositionLayer::start_position` on a UTF-16 parse.

use super::utf16_parse_fixture::{first_of_kind, parse_utf16};
use ::tree_sitter::Point;

#[test]
fn utf16_semicolon_after_multibyte_string_starts_at_its_utf8_column() {
    let (tree, layer) = parse_utf16();
    let semicolon = first_of_kind(tree.root_node(), ";").unwrap();
    assert_eq!(semicolon.start_position(), Point::new(0, 42));
    assert_eq!(layer.start_position(semicolon), Point::new(0, 24));
}

#[test]
fn utf16_function_name_after_crlf_starts_at_its_utf8_row_and_column() {
    let (tree, layer) = parse_utf16();
    let function = first_of_kind(tree.root_node(), "function_item").unwrap();
    let name = first_of_kind(function, "identifier").unwrap();
    assert_eq!(name.start_position(), Point::new(1, 6));
    assert_eq!(layer.start_position(function), Point::new(1, 0));
    assert_eq!(layer.start_position(name), Point::new(1, 3));
}
