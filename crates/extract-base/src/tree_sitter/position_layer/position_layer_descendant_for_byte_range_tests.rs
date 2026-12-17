// codechi:test zit
use super::{parse_source, utf16_parse_fixture::SOURCE, ParseEncoding};
use ::tree_sitter::Parser;

#[test]
fn zut_utf8_range_finds_the_same_identifier_in_both_encodings() {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let (utf8_tree, utf8_layer) = parse_source(&mut parser, SOURCE, ParseEncoding::Utf8).unwrap();
    let (utf16_tree, utf16_layer) = parse_source(&mut parser, SOURCE, ParseEncoding::Utf16).unwrap();
    let utf8 = utf8_layer.descendant_for_byte_range(utf8_tree.root_node(), 30..31).unwrap();
    let utf16 = utf16_layer.descendant_for_byte_range(utf16_tree.root_node(), 30..31).unwrap();
    assert_eq!(utf8.kind(), "identifier");
    assert_eq!(utf16.kind(), utf8.kind());
    assert_eq!(utf8_layer.byte_range(utf8), 30..31);
    assert_eq!(utf16_layer.byte_range(utf16), 30..31);
}
