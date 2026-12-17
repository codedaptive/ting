// codechi:test rit
use super::PascalExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn the_grammar_parses_a_unit_to_the_forks_root() {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&PascalExtractor.grammar()).unwrap();
    let tree = parser.parse("unit U; interface implementation end.", None).unwrap();
    assert_eq!(tree.root_node().kind(), "root");
    assert!(!tree.root_node().has_error());
}

#[test]
fn the_walker_reads_pascals_own_metadata() {
    let source = "unit U; interface const C = 1; implementation end.";
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&PascalExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let metadata = PascalExtractor.metadata();
    // pascal.ts:64-67: never exported, where the trait default leaves it unset.
    assert_eq!(metadata.is_exported(tree.root_node(), &WalkSource::utf8(source)), Some(false));
}
