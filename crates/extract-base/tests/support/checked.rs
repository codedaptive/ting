use extract_base::tree_sitter::extract_tree_sitter;
use extract_base_context::LanguageExtractor;
use shared_model::ExtractionResult;

/// Keep grammar recovery out of cases that exercise only the declaration walk.
pub fn extract(path: &str, source: &str, native: impl LanguageExtractor) -> ExtractionResult {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).unwrap();
    assert!(!parser.parse(source, None).unwrap().root_node().has_error(), "{source}");
    extract_tree_sitter(path, source, &native)
}
