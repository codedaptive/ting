//! Tests that `PositionLayer` reads the same UTF-8 positions from a UTF-8 and a UTF-16 parse.

use ::tree_sitter::{Node, Parser, Point};
use extract_base_positions::{parse_source, OffsetMap, ParseEncoding, PositionLayer};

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
fn trees_share_the_original_utf8_ranges_text_and_points() {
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
        assert_eq!(
            utf8_layer.start_position(utf8),
            utf16_layer.start_position(utf16),
            "{}",
            utf8.kind()
        );
        assert_eq!(
            utf8_layer.end_position(utf8),
            utf16_layer.end_position(utf16),
            "{}",
            utf8.kind()
        );
    }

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

    let (utf8_tree, _) = parse_source(&mut parser(), SOURCE, ParseEncoding::Utf8).unwrap();
    let (utf16_tree, layer) = parse_source(&mut parser(), SOURCE, ParseEncoding::Utf16).unwrap();
    let mut utf8_nodes = Vec::new();
    let mut utf16_nodes = Vec::new();
    preorder(utf8_tree.root_node(), &mut utf8_nodes);
    preorder(utf16_tree.root_node(), &mut utf16_nodes);
    let utf8 = utf8_nodes
        .into_iter()
        .filter(|node| node.kind() == "function_item")
        .nth(1)
        .unwrap();
    let utf16 = utf16_nodes
        .into_iter()
        .filter(|node| node.kind() == "function_item")
        .nth(1)
        .unwrap();
    assert_ne!(utf16.start_byte(), utf8.start_byte());
    assert_eq!(layer.byte_range(utf16), 33..42);
    assert_eq!(layer.start_byte(utf16), 33);
    assert_eq!(layer.end_byte(utf16), 42);
    assert_eq!(layer.start_position(utf16), Point::new(1, 0));
    assert_eq!(layer.end_position(utf16), Point::new(1, 9));

    let (tree, layer) = parse_source(&mut parser(), SOURCE, ParseEncoding::Utf16).unwrap();
    let mut nodes = Vec::new();
    preorder(tree.root_node(), &mut nodes);
    let literal = nodes.into_iter().find(|node| node.kind() == "string_literal").unwrap();
    assert_eq!(layer.text(literal, SOURCE), "\"é中😀\"");
}

#[test]
fn walk_source_looks_up_ranges_in_either_encoding_including_empty_input() {
    for encoding in [ParseEncoding::Utf8, ParseEncoding::Utf16] {
        let mut parser = Parser::new();
        parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
        let (tree, layer) = parse_source(&mut parser, "", encoding).unwrap();
        let root = tree.root_node();
        assert!(!root.has_error());
        assert_eq!(layer.byte_range(root), 0..0);
    }

    for encoding in [ParseEncoding::Utf8, ParseEncoding::Utf16] {
        let (tree, layer) = parse_source(&mut parser(), SOURCE, encoding).unwrap();
        let source = extract_base_positions::WalkSource {
            text: SOURCE,
            layer: &layer,
        };
        let at = SOURCE.find("b()").unwrap();
        let node = source.descendant_for_byte_range(tree.root_node(), at..at + 1).unwrap();
        assert_eq!(node.kind(), "identifier");
        assert_eq!(source.node_text(node), "b");
        assert_eq!(source.byte_range(node), at..at + 1);
        assert_eq!(source.start_byte(node), at);
        assert_eq!(source.end_byte(node), at + 1);
        assert_eq!(source.start_position(node), Point::new(1, 3));
        assert_eq!(source.end_position(node), Point::new(1, 4));
    }
}

#[test]
fn a_parser_without_a_grammar_returns_no_tree() {
    for encoding in [ParseEncoding::Utf8, ParseEncoding::Utf16] {
        assert!(parse_source(&mut Parser::new(), "a", encoding).is_none());
    }
}

#[test]
fn identity_reads_the_written_bytes() {
    let tree = parser().parse(SOURCE, None).unwrap();
    let source = extract_base_positions::WalkSource::utf8(SOURCE);
    let root = tree.root_node();
    assert_eq!(source.node_text(root), SOURCE);
    assert_eq!(PositionLayer::identity().byte_range(root), 0..SOURCE.len());
}
