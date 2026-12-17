// codechi:test zit
use super::{utf16_parse_fixture::SOURCE, PositionLayer};
use ::tree_sitter::{Node, Parser};

fn check_node(layer: &PositionLayer, node: Node<'_>) {
    assert_eq!(layer.start_byte(node), node.start_byte());
    assert_eq!(layer.byte_range(node), node.byte_range());
    for child in node.children(&mut node.walk()) {
        check_node(layer, child);
    }
}

#[test]
fn zut_identity_layer_returns_raw_utf8_node_offsets() {
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let tree = parser.parse(SOURCE, None).unwrap();
    check_node(PositionLayer::identity(), tree.root_node());
}
