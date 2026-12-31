// codechi:test zut
use super::pascal_grammar;

#[test]
fn the_pinned_grammar_loads_into_the_workspace_tree_sitter_and_parses_a_unit() {
    let mut parser = ::tree_sitter::Parser::new();
    parser
        .set_language(&pascal_grammar())
        .expect("tree-sitter-pascal loads into tree-sitter 0.25");
    let tree = parser
        .parse("unit U;\ninterface\nimplementation\nend.\n", None)
        .expect("a tree");
    let root = tree.root_node();
    assert!(!root.has_error());
    assert_eq!(root.kind(), "root");
    assert_eq!(root.named_child(0).map(|n| n.kind()), Some("unit"));
}
