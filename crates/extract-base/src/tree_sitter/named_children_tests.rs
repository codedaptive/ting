// codechi:test zut
use super::named_children;

fn kinds(source: &str) -> Vec<String> {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let item = tree.root_node().named_child(0).unwrap();
    named_children(item).into_iter().map(|c| c.kind().to_string()).collect()
}

// Named children only, in source order: `fn`, `(`, `)`, `{` and `}` are anonymous.
#[test]
fn zut_named_children_are_listed_in_order_without_anonymous_tokens() {
    assert_eq!(kinds("fn f(a: u8) {}"), ["identifier", "parameters", "block"]);
}

#[test]
fn zut_a_leaf_has_no_named_children() {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
    let tree = parser.parse("x;", None).unwrap();
    let leaf = tree.root_node().named_child(0).unwrap().named_child(0).unwrap();
    assert_eq!(leaf.kind(), "identifier");
    assert!(named_children(leaf).is_empty());
}
