// codechi:test zit
//! Tests for `PositionLayer::start_byte` on a UTF-16 parse.

use super::utf16_parse_fixture::{first_of_kind, parse_utf16};

#[test]
fn utf16_function_after_multibyte_line_starts_at_its_utf8_byte() {
    let (tree, layer) = parse_utf16();
    let function = first_of_kind(tree.root_node(), "function_item").unwrap();
    assert_eq!(function.start_byte(), 48);
    assert_eq!(layer.start_byte(function), 27);
}

#[test]
fn utf16_semicolon_after_multibyte_string_starts_at_its_utf8_byte() {
    let (tree, layer) = parse_utf16();
    let semicolon = first_of_kind(tree.root_node(), ";").unwrap();
    assert_eq!(semicolon.start_byte(), 42);
    assert_eq!(layer.start_byte(semicolon), 24);
}
