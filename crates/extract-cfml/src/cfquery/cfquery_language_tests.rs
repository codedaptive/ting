// codechi:test zit
//! The cfquery mappings of cfquery.ts.

use super::CfqueryExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn zut_cfquery_extractor_reports_cfquery_and_maps_only_calls() {
    let extractor = CfqueryExtractor;
    assert_eq!(extractor.language(), Language::Cfquery);
    assert_eq!(extractor.call_types(), &["call_expression"]);
    assert!(extractor.function_types().is_empty() && extractor.class_types().is_empty());
    assert!(extractor.import_types().is_empty() && extractor.variable_types().is_empty());
}

#[test]
fn zut_the_vendored_cfquery_grammar_parses_a_hash_call() {
    let mut parser = ::tree_sitter::Parser::new();
    assert!(parser.set_language(&CfqueryExtractor.grammar()).is_ok());
    let tree = parser.parse("SELECT 1 WHERE id = #getSiteId()#", None).unwrap();
    assert!(tree.root_node().to_sexp().contains("call_expression"));
}
