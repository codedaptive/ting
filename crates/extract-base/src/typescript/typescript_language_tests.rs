// codechi:test zit
// Fork 4fdda779 languages/typescript.ts:185-212: grammar per language and the declaration type lists.
use super::TypeScriptExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::Language;

fn parses_jsx(language: Language) -> bool {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&TypeScriptExtractor { language }.grammar()).unwrap();
    !parser.parse("const a = <div />;", None).unwrap().root_node().has_error()
}

#[test]
fn tsx_uses_the_tsx_grammar_and_typescript_does_not() {
    assert!(parses_jsx(Language::Tsx));
    assert!(!parses_jsx(Language::Typescript));
}

#[test]
fn type_lists_match_the_fork() {
    let ts = TypeScriptExtractor { language: Language::Typescript };
    assert_eq!(ts.function_types(), ["function_declaration", "generator_function_declaration", "arrow_function", "function_expression", "generator_function"]);
    assert_eq!(ts.class_types(), ["class_declaration", "abstract_class_declaration", "class"]);
    assert_eq!(ts.method_types(), ["method_definition", "public_field_definition", "method_signature", "abstract_method_signature"]);
    assert_eq!(ts.property_types(), ["property_signature"]);
    assert_eq!(ts.interface_types(), ["interface_declaration"]);
    assert!(ts.struct_types().is_empty());
    assert_eq!(ts.enum_types(), ["enum_declaration"]);
    assert_eq!(ts.enum_member_types(), ["property_identifier", "enum_assignment"]);
    assert_eq!(ts.type_alias_types(), ["type_alias_declaration"]);
    assert_eq!(ts.import_types(), ["import_statement"]);
    assert_eq!(ts.call_types(), ["call_expression"]);
    assert_eq!(ts.variable_types(), ["lexical_declaration", "variable_declaration"]);
    assert_eq!((ts.name_field(), ts.body_field(), ts.params_field(), ts.return_field()), ("name", "body", "parameters", "return_type"));
}
