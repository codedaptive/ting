// codechi:test zit
use super::{utf16_parse_fixture::{first_of_kind, parse_utf16, SOURCE}, WalkSource};

#[test]
fn zut_utf16_node_text_is_the_original_utf8_identifier_and_outlives_the_wrapper() {
    let (tree, layer) = parse_utf16();
    let function = first_of_kind(tree.root_node(), "function_item").unwrap();
    let identifier = first_of_kind(function, "identifier").unwrap();
    let text = {
        let source = WalkSource { text: SOURCE, layer: &layer };
        source.node_text(identifier)
    };
    assert_eq!(text, "b");
}
