// codechi:test zit
use super::ObjcExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::{Language, NodeKind};

#[test]
fn zut_the_vendored_objc_grammar_loads_into_a_parser() {
    let mut parser = ::tree_sitter::Parser::new();
    assert!(parser.set_language(&ObjcExtractor.grammar()).is_ok());
}

// objc.ts objcExtractor: the mappings as the fork writes them.
#[test]
fn zut_mappings_match_the_fork() {
    let e = ObjcExtractor;
    assert_eq!(e.language(), Language::Objc);
    assert_eq!(e.function_types(), ["function_definition"]);
    assert_eq!(e.class_types(), ["class_interface"]);
    assert_eq!(e.method_types(), ["method_definition"]);
    assert_eq!(e.interface_types(), ["protocol_declaration"]);
    assert_eq!(e.struct_types(), ["struct_specifier"]);
    assert_eq!(e.union_types(), ["union_specifier"]);
    assert_eq!(e.enum_types(), ["enum_specifier"]);
    assert_eq!(e.enum_member_types(), ["enumerator"]);
    assert_eq!(e.type_alias_types(), ["type_definition"]);
    assert_eq!(e.import_types(), ["preproc_include"]);
    assert_eq!(e.call_types(), ["call_expression", "message_expression"]);
    assert_eq!(e.variable_types(), ["declaration"]);
    assert_eq!(e.property_types(), ["property_declaration"]);
    assert_eq!((e.name_field(), e.body_field(), e.params_field()), ("declarator", "body", "parameters"));
}

// objc.ts interfaceKind: 'protocol'.
#[test]
fn zut_protocols_are_protocols() {
    assert_eq!(ObjcExtractor.options().interface_kind, Some(NodeKind::Protocol));
}
