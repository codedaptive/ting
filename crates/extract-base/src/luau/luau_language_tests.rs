// codechi:test zit
// Fork 4fdda779 languages/luau.ts extends the Lua mappings with type definitions.
use super::LuauExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn zut_luau_grammar_and_language() {
    let luau = LuauExtractor::default();
    assert_eq!(luau.grammar(), ::kernel::langs::grammar_for("luau").unwrap());
    assert_eq!(luau.language(), Language::Luau);
}

#[test]
fn zut_luau_type_lists_and_fields_match_the_fork() {
    let luau = LuauExtractor::default();
    assert_eq!(luau.function_types(), ["function_declaration"]);
    assert_eq!(luau.call_types(), ["function_call"]);
    assert_eq!(luau.variable_types(), ["variable_declaration", "assignment_statement"]);
    assert_eq!(luau.type_alias_types(), ["type_definition"]);
    assert!(luau.class_types().is_empty());
    assert!(luau.method_types().is_empty());
    assert!(luau.interface_types().is_empty());
    assert!(luau.struct_types().is_empty());
    assert!(luau.union_types().is_empty());
    assert!(luau.enum_types().is_empty());
    assert!(luau.enum_member_types().is_empty());
    assert!(luau.field_types().is_empty());
    assert!(luau.property_types().is_empty());
    assert!(luau.import_types().is_empty());
    assert!(luau.instantiation_types().is_empty());
    assert!(luau.package_types().is_empty());
    assert_eq!((luau.name_field(), luau.body_field(), luau.params_field()), ("name", "body", "parameters"));
}
