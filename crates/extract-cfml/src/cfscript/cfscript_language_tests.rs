// codechi:test zit
//! The cfscript mappings of cfscript.ts.

use super::CfscriptExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn zut_cfscript_extractor_maps_the_cfscript_ts_types() {
    let extractor = CfscriptExtractor;
    assert_eq!(extractor.language(), Language::Cfscript);
    assert_eq!(extractor.function_types(), &["function_declaration", "function_expression", "arrow_function"]);
    assert_eq!(extractor.class_types(), &["component"]);
    assert_eq!(extractor.method_types(), &["function_declaration", "method_definition"]);
    assert_eq!(extractor.import_types(), &["import_statement", "include_statement"]);
    assert_eq!(extractor.call_types(), &["call_expression"]);
    assert_eq!(extractor.variable_types(), &["variable_declaration"]);
    assert_eq!(extractor.property_types(), &["property_declaration"]);
    assert!(extractor.interface_types().is_empty() && extractor.enum_types().is_empty());
    assert_eq!((extractor.name_field(), extractor.body_field(), extractor.params_field()), ("name", "body", "parameters"));
}

#[test]
fn zut_the_vendored_cfscript_grammar_parses_a_component() {
    let mut parser = ::tree_sitter::Parser::new();
    assert!(parser.set_language(&CfscriptExtractor.grammar()).is_ok());
    let tree = parser.parse("component { function a() {} }", None).unwrap();
    assert_eq!(tree.root_node().named_child(0).map(|n| n.kind()), Some("component"));
}
