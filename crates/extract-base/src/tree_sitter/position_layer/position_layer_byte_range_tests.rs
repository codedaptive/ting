// codechi:test zit
//! Tests for `PositionLayer::byte_range` on a UTF-16 parse.

use super::utf16_parse_fixture::{first_of_kind, parse_utf16};

#[test]
fn utf16_function_spans_its_utf8_bytes() {
    let (tree, layer) = parse_utf16();
    let function = first_of_kind(tree.root_node(), "function_item").unwrap();
    assert_eq!(function.byte_range(), 48..66);
    assert_eq!(layer.byte_range(function), 27..36);
}

#[test]
fn utf16_string_literal_spans_its_multibyte_utf8_bytes() {
    let (tree, layer) = parse_utf16();
    let literal = first_of_kind(tree.root_node(), "string_literal").unwrap();
    assert_eq!(literal.byte_range(), 32..42);
    assert_eq!(layer.byte_range(literal), 16..24);
}
