// codechi:test zit
//! The COBOL language and the vendored COBOL grammar reported by its extractor configuration.

use super::CobolExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

/// Whether `node` or any node under it is of `kind`.
fn has_kind(node: ::tree_sitter::Node, kind: &str) -> bool {
    let mut cursor = node.walk();
    node.kind() == kind || node.children(&mut cursor).any(|child| has_kind(child, kind))
}

#[test]
fn zut_cobol_extractor_reports_cobol_language() {
    assert_eq!(CobolExtractor.language(), Language::Cobol);
}

#[test]
fn zut_the_vendored_cobol_grammar_loads_into_a_parser() {
    let mut parser = ::tree_sitter::Parser::new();
    assert!(parser.set_language(&CobolExtractor.grammar()).is_ok());
}

#[test]
fn zut_the_vendored_cobol_grammar_parses_a_fixed_format_program() {
    let source = concat!(
        "       IDENTIFICATION DIVISION.\n",
        "       PROGRAM-ID. HELLO.\n",
        "       PROCEDURE DIVISION.\n",
        "           DISPLAY 'HI'.\n",
        "           STOP RUN.\n",
    );
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&CobolExtractor.grammar()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    assert!(has_kind(tree.root_node(), "program_definition"), "{}", tree.root_node().to_sexp());
}
