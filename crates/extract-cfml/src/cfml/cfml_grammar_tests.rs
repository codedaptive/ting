// codechi:test zut
//! The vendored cfml grammar loads and reads a component as the tag walk expects.

use super::cfml_grammar;

#[test]
fn zut_the_vendored_cfml_grammar_parses_a_component_open_tag() {
    let mut parser = ::tree_sitter::Parser::new();
    assert!(parser.set_language(&cfml_grammar()).is_ok());
    let tree = parser.parse("<cfcomponent>\n</cfcomponent>\n", None).unwrap();
    let kinds: Vec<&str> = (0..tree.root_node().named_child_count())
        .filter_map(|i| tree.root_node().named_child(i))
        .map(|n| n.kind())
        .collect();
    assert_eq!(kinds, ["cf_component_open_tag", "cf_component_close_tag"]);
}
