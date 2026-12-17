// codechi:test zit
//! Tests for `PositionLayer::text` on a UTF-16 parse.

use super::utf16_parse_fixture::{first_of_kind, parse_utf16, SOURCE};

#[test]
fn utf16_string_literal_text_includes_its_multibyte_characters() {
    let (tree, layer) = parse_utf16();
    let literal = first_of_kind(tree.root_node(), "string_literal").unwrap();
    assert_eq!(layer.text(literal, SOURCE), "\"é😀\"");
}

#[test]
fn utf16_function_text_is_its_utf8_slice_after_the_crlf() {
    let (tree, layer) = parse_utf16();
    let function = first_of_kind(tree.root_node(), "function_item").unwrap();
    assert_eq!(layer.text(function, SOURCE), "fn b() {}");
}
