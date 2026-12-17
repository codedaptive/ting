// codechi:test zit
use super::ArktsExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

// a struct has class_declaration's `name:` (a type identifier) and `body:` fields (arkts.ts:16-19).
#[test]
fn zut_the_grammar_parses_a_component_struct() {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&ArktsExtractor::default().grammar()).unwrap();
    let tree = parser.parse("struct S {}", None).unwrap();
    assert_eq!(tree.root_node().to_sexp(), "(program (struct_declaration name: (type_identifier) body: (struct_body)))");
}

#[test]
fn zut_the_grammar_is_abi_14() {
    assert_eq!(ArktsExtractor::default().grammar().abi_version(), 14);
}

#[test]
fn zut_the_language_is_arkts() {
    assert_eq!(ArktsExtractor::default().language(), Language::Arkts);
}

#[test]
fn zut_structs_are_the_struct_declarations() {
    assert_eq!(ArktsExtractor::default().struct_types(), ["struct_declaration"]);
}

#[test]
fn zut_components_and_detached_chains_are_calls() {
    assert_eq!(
        ArktsExtractor::default().call_types(),
        ["call_expression", "arkui_component_expression", "leading_dot_expression"]
    );
}

// every other mapping is TypeScript's (arkts.ts:98, `...typescriptExtractor`).
#[test]
fn zut_the_other_mappings_are_typescripts() {
    let arkts = ArktsExtractor::default();
    assert_eq!(
        arkts.function_types(),
        ["function_declaration", "generator_function_declaration", "arrow_function", "function_expression", "generator_function"]
    );
    assert_eq!(arkts.class_types(), ["class_declaration", "abstract_class_declaration", "class"]);
    assert_eq!(
        arkts.method_types(),
        ["method_definition", "public_field_definition", "method_signature", "abstract_method_signature"]
    );
    assert_eq!(arkts.property_types(), ["property_signature"]);
    assert_eq!(arkts.interface_types(), ["interface_declaration"]);
    assert_eq!(arkts.enum_types(), ["enum_declaration"]);
    assert_eq!(arkts.enum_member_types(), ["property_identifier", "enum_assignment"]);
    assert_eq!(arkts.type_alias_types(), ["type_alias_declaration"]);
    assert_eq!(arkts.import_types(), ["import_statement"]);
    assert_eq!(arkts.variable_types(), ["lexical_declaration", "variable_declaration"]);
}
