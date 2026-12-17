// codechi:test zit
use super::WalkSource;
use ::tree_sitter::Parser;

#[test]
fn zut_utf8_constructor_uses_identity_for_a_utf8_tree() {
    let text = "fn café() {}";
    let mut parser = Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let tree = parser.parse(text, None).unwrap();
    let node = tree.root_node().named_child(0).unwrap().child_by_field_name("name").unwrap();
    let source = WalkSource::utf8(text);
    assert_eq!(source.node_text(node), "café");
    assert_eq!(source.byte_range(node), node.byte_range());
    assert_eq!(source.layer.start_byte(node), node.start_byte());
}
