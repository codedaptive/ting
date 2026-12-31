// codechi:test zit
//! Tests that `PositionLayer` reads the same UTF-8 positions from a UTF-8 and a UTF-16 parse.

use crate::tree_sitter::{parse_source, OffsetMap, ParseEncoding, PositionLayer};
use ::tree_sitter::{Node, Parser, Point};

const SOURCE: &str = "fn a() { let s = \"é中😀\"; }\r\nfn b() {}\r\n";

fn parser() -> Parser {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    parser
}

fn preorder<'a>(node: Node<'a>, nodes: &mut Vec<Node<'a>>) {
    nodes.push(node);
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        preorder(child, nodes);
    }
}

#[test]
fn both_parse_encodings_report_the_same_positions_for_every_node() {
    let (utf8_tree, utf8_layer) = parse_source(&mut parser(), SOURCE, ParseEncoding::Utf8).unwrap();
    let (utf16_tree, utf16_layer) = parse_source(&mut parser(), SOURCE, ParseEncoding::Utf16).unwrap();
    assert!(!utf8_tree.root_node().has_error());
    assert!(!utf16_tree.root_node().has_error());
    let mut utf8_nodes = Vec::new();
    let mut utf16_nodes = Vec::new();
    preorder(utf8_tree.root_node(), &mut utf8_nodes);
    preorder(utf16_tree.root_node(), &mut utf16_nodes);
    assert_eq!(utf8_nodes.len(), utf16_nodes.len());
    for (utf8, utf16) in utf8_nodes.into_iter().zip(utf16_nodes) {
        assert_eq!(utf8.kind(), utf16.kind());
        assert_eq!(utf8_layer.byte_range(utf8), utf16_layer.byte_range(utf16), "{}", utf8.kind());
        assert_eq!(utf8_layer.start_byte(utf8), utf16_layer.start_byte(utf16), "{}", utf8.kind());
        assert_eq!(utf8_layer.end_byte(utf8), utf16_layer.end_byte(utf16), "{}", utf8.kind());
        assert_eq!(utf8_layer.start_position(utf8), utf16_layer.start_position(utf16), "{}", utf8.kind());
        assert_eq!(utf8_layer.end_position(utf8), utf16_layer.end_position(utf16), "{}", utf8.kind());
    }
}

#[test]
fn new_utf8_layer_returns_raw_node_positions() {
    let tree = parser().parse(SOURCE, None).unwrap();
    assert!(!tree.root_node().has_error());
    let layer = PositionLayer::new(OffsetMap::new(SOURCE, ParseEncoding::Utf8));
    let mut nodes = Vec::new();
    preorder(tree.root_node(), &mut nodes);
    for node in nodes {
        assert_eq!(layer.byte_range(node), node.byte_range(), "{}", node.kind());
        assert_eq!(layer.start_byte(node), node.start_byte(), "{}", node.kind());
        assert_eq!(layer.end_byte(node), node.end_byte(), "{}", node.kind());
        assert_eq!(layer.start_position(node), node.start_position(), "{}", node.kind());
        assert_eq!(layer.end_position(node), node.end_position(), "{}", node.kind());
    }
}

#[test]
fn utf16_second_function_has_hand_checked_utf8_range_and_position() {
    let (utf8_tree, _) = parse_source(&mut parser(), SOURCE, ParseEncoding::Utf8).unwrap();
    let (utf16_tree, layer) = parse_source(&mut parser(), SOURCE, ParseEncoding::Utf16).unwrap();
    let mut utf8_nodes = Vec::new();
    let mut utf16_nodes = Vec::new();
    preorder(utf8_tree.root_node(), &mut utf8_nodes);
    preorder(utf16_tree.root_node(), &mut utf16_nodes);
    let utf8 = utf8_nodes.into_iter().filter(|node| node.kind() == "function_item").nth(1).unwrap();
    let utf16 = utf16_nodes.into_iter().filter(|node| node.kind() == "function_item").nth(1).unwrap();
    assert_ne!(utf16.start_byte(), utf8.start_byte());
    assert_eq!(layer.byte_range(utf16), 33..42);
    assert_eq!(layer.start_byte(utf16), 33);
    assert_eq!(layer.end_byte(utf16), 42);
    assert_eq!(layer.start_position(utf16), Point::new(1, 0));
    assert_eq!(layer.end_position(utf16), Point::new(1, 9));
}

#[test]
fn utf16_text_slices_the_original_utf8_source() {
    let (tree, layer) = parse_source(&mut parser(), SOURCE, ParseEncoding::Utf16).unwrap();
    let mut nodes = Vec::new();
    preorder(tree.root_node(), &mut nodes);
    let literal = nodes.into_iter().find(|node| node.kind() == "string_literal").unwrap();
    assert_eq!(layer.text(literal, SOURCE), "\"é中😀\"");
}
