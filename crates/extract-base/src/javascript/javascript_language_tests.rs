// codechi:test zit
// Fork 4fdda779 languages/javascript.ts:5-20: the JavaScript grammar (JSX included) and the type lists.
use super::JavaScriptExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn both_languages_parse_jsx() {
    for language in [Language::Javascript, Language::Jsx] {
        let mut parser = ::tree_sitter::Parser::new();
        parser.set_language(&JavaScriptExtractor { language }.grammar()).unwrap();
        assert!(!parser.parse("const a = <div />;", None).unwrap().root_node().has_error(), "{language:?}");
    }
}

#[test]
fn type_lists_match_the_fork() {
    let js = JavaScriptExtractor { language: Language::Javascript };
    assert_eq!(js.function_types(), ["function_declaration", "generator_function_declaration", "arrow_function", "function_expression", "generator_function"]);
    assert_eq!(js.class_types(), ["class_declaration", "class"]);
    assert_eq!(js.method_types(), ["method_definition", "field_definition"]);
    for empty in [js.interface_types(), js.struct_types(), js.enum_types(), js.type_alias_types(), js.property_types()] {
        assert!(empty.is_empty());
    }
    assert_eq!(js.import_types(), ["import_statement"]);
    assert_eq!(js.call_types(), ["call_expression"]);
    assert_eq!(js.variable_types(), ["lexical_declaration", "variable_declaration"]);
    assert_eq!((js.name_field(), js.body_field(), js.params_field()), ("name", "body", "parameters"));
}
