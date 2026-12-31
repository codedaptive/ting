// codechi:test zit
use super::{extract_tree_sitter, LanguageExtractor};
use ::shared::Language;

struct NoMappings;
impl LanguageExtractor for NoMappings {
    fn grammar(&self) -> ::tree_sitter::Language {
        tree_sitter_rust::LANGUAGE.into()
    }
    fn language(&self) -> Language {
        Language::Rust
    }
}
#[test]
fn an_unmapped_grammar_does_not_extract_declarations_or_calls_by_hardcoded_language() {
    let result = extract_tree_sitter("x.rs", "fn f() { target(); }", &NoMappings);
    assert_eq!(result.nodes.len(), 1);
    assert!(result.unresolved_references.is_empty());
}
