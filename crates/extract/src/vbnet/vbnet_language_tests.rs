// codechi:test zit
//! The VB.NET language and the vendored VB.NET grammar reported by its extractor configuration.

use super::VbnetExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

/// Whether `node` or any node under it is of `kind`.
fn has_kind(node: ::tree_sitter::Node, kind: &str) -> bool {
    let mut cursor = node.walk();
    node.kind() == kind || node.children(&mut cursor).any(|child| has_kind(child, kind))
}

#[test]
fn zut_vbnet_extractor_reports_vbnet_language() {
    assert_eq!(VbnetExtractor.language(), Language::Vbnet);
}

#[test]
fn zut_the_vendored_vbnet_grammar_loads_into_a_parser() {
    let mut parser = ::tree_sitter::Parser::new();
    assert!(parser.set_language(&VbnetExtractor.grammar()).is_ok());
}

#[test]
fn zut_the_vendored_vbnet_grammar_parses_a_class() {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&VbnetExtractor.grammar()).unwrap();
    let tree = parser.parse("Class A\nEnd Class\n", None).unwrap();
    assert!(has_kind(tree.root_node(), "class_declaration"), "{}", tree.root_node().to_sexp());
}
