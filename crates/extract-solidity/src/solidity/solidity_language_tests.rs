// codechi:test zit
use super::SolidityExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn the_grammar_loads_and_parses_a_contract() {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&SolidityExtractor.grammar()).unwrap();
    let tree = parser.parse("contract C {}", None).unwrap();
    assert_eq!(
        tree.root_node().to_sexp(),
        "(source_file (contract_declaration name: (identifier) body: (contract_body)))"
    );
}

#[test]
fn the_grammar_is_abi_14() {
    assert_eq!(SolidityExtractor.grammar().abi_version(), 14);
}

#[test]
fn the_language_is_solidity() {
    assert_eq!(SolidityExtractor.language(), Language::Solidity);
}

#[test]
fn methods_include_the_nameless_callables() {
    assert_eq!(
        SolidityExtractor.method_types(),
        ["function_definition", "modifier_definition", "constructor_definition", "fallback_receive_definition"]
    );
}

#[test]
fn state_variables_are_both_fields_and_variables() {
    assert_eq!(SolidityExtractor.field_types(), ["state_variable_declaration", "struct_member"]);
    assert_eq!(SolidityExtractor.variable_types(), ["state_variable_declaration", "constant_variable_declaration"]);
}

#[test]
fn emit_revert_and_modifier_invocations_are_calls() {
    assert_eq!(
        SolidityExtractor.call_types(),
        ["call_expression", "emit_statement", "revert_statement", "modifier_invocation"]
    );
}

#[test]
fn enum_values_are_left_to_the_hook() {
    assert!(SolidityExtractor.enum_member_types().is_empty());
}
