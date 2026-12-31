// codechi:test zit
use super::{utf16_parse_fixture::{first_of_kind, parse_utf16, SOURCE}, WalkSource};

#[test]
fn zut_end_byte_uses_layer_offset() {
    let (tree, layer) = parse_utf16();
    let node = first_of_kind(tree.root_node(), "function_item").unwrap();
    let source = WalkSource { text: SOURCE, layer: &layer };
    assert_eq!(source.end_byte(node), 36);
    assert_eq!(source.end_byte(node), layer.end_byte(node));
}
