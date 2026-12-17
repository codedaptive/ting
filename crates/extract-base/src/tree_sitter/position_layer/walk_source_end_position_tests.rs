// codechi:test zit
use super::{utf16_parse_fixture::{first_of_kind, parse_utf16, SOURCE}, WalkSource};
use ::tree_sitter::Point;

#[test]
fn zut_end_position_uses_layer_point() {
    let (tree, layer) = parse_utf16();
    let node = first_of_kind(tree.root_node(), "function_item").unwrap();
    let source = WalkSource { text: SOURCE, layer: &layer };
    assert_eq!(source.end_position(node), Point::new(1, 9));
    assert_eq!(source.end_position(node), layer.end_position(node));
}
