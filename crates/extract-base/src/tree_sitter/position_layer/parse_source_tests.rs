// codechi:test zit
//! Tests for `parse_source` in both encodings.

use crate::tree_sitter::{parse_source, ParseEncoding};
use ::tree_sitter::Parser;

#[test]
fn empty_source_parses_to_an_empty_root_in_both_encodings() {
    for encoding in [ParseEncoding::Utf8, ParseEncoding::Utf16] {
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let (tree, layer) = parse_source(&mut parser, "", encoding).unwrap();
        let root = tree.root_node();
        assert!(!root.has_error());
        assert_eq!(layer.byte_range(root), 0..0);
    }
}

#[test]
fn utf16_root_end_byte_is_the_utf8_source_length() {
    let source = "fn a() { let s = \"é中😀\"; }\r\nfn b() {}\r\n";
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let (tree, layer) = parse_source(&mut parser, source, ParseEncoding::Utf16).unwrap();
    assert!(!tree.root_node().has_error());
    assert_eq!(layer.end_byte(tree.root_node()), 44);
    assert_eq!(layer.end_byte(tree.root_node()), source.len());
}
