// codechi:test zit
use super::{utf16_parse_fixture::{first_of_kind, parse_utf16, SOURCE}, WalkSource};

#[test]
fn zut_byte_range_uses_layer_offsets() {
    let (tree, layer) = parse_utf16();
    let node = first_of_kind(tree.root_node(), "function_item").unwrap();
    let source = WalkSource { text: SOURCE, layer: &layer };
    assert_eq!(source.byte_range(node), 27..36);
    assert_eq!(source.byte_range(node), layer.byte_range(node));
}
