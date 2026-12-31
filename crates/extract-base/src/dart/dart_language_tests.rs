// codechi:test zit
// Fork 4fdda779 languages/dart.ts:520-557, 628-632, 647-650: the grammar, the type lists and the walker options.
use super::DartExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn zut_the_dart_grammar_parses_dart() {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&DartExtractor.grammar()).unwrap();
    assert!(!parser.parse("mixin M {}\n", None).unwrap().root_node().has_error());
    assert_eq!(DartExtractor.language(), Language::Dart);
}

#[test]
fn zut_type_lists_match_the_fork() {
    let d = DartExtractor;
    assert_eq!(d.function_types(), ["function_signature"]);
    assert_eq!(d.class_types(), ["class_definition"]);
    assert_eq!(d.method_types(), ["method_signature", "constructor_signature", "constant_constructor_signature", "redirecting_factory_constructor_signature"]);
    assert!(d.interface_types().is_empty() && d.struct_types().is_empty());
    assert_eq!(d.enum_types(), ["enum_declaration"]);
    assert_eq!(d.enum_member_types(), ["enum_constant"]);
    assert_eq!(d.type_alias_types(), ["type_alias"]);
    assert_eq!(d.import_types(), ["import_or_export", "part_directive"]);
    assert!(d.call_types().is_empty() && d.variable_types().is_empty());
    assert_eq!((d.name_field(), d.body_field(), d.params_field(), d.return_field()), ("name", "body", "formal_parameter_list", "type"));
}

#[test]
fn zut_options_match_the_fork() {
    let options = DartExtractor.options();
    assert_eq!(options.extra_class_types, ["mixin_declaration", "extension_declaration", "extension_type_declaration"]);
    assert_eq!(options.docstring_step_over, ["annotation"]);
    assert_eq!(options.decorator_step_over, ["comment", "documentation_comment"]);
    assert!(!options.methods_are_top_level && !options.signature_as_written);
}
