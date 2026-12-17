// codechi:test zit
use super::{utf16_parse_fixture::{parse_utf16, SOURCE}, WalkSource};

#[test]
fn zut_descendant_uses_utf8_range_through_layer() {
    let (tree, layer) = parse_utf16();
    let root = tree.root_node();
    let source = WalkSource { text: SOURCE, layer: &layer };
    let node = source.descendant_for_byte_range(root, 30..31).unwrap();
    assert_eq!(node.kind(), "identifier");
    assert_eq!(source.node_text(node), "b");
    assert_eq!(Some(node), layer.descendant_for_byte_range(root, 30..31));
}
