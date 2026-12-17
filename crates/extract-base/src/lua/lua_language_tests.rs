// codechi:test zit
// Fork 4fdda779 languages/lua.ts: grammar, declaration mappings and field names.
use super::LuaExtractor;
use crate::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn zut_lua_grammar_and_language() {
    let lua = LuaExtractor::default();
    assert_eq!(lua.grammar(), ::kernel::langs::grammar_for("lua").unwrap());
    assert_eq!(lua.language(), Language::Lua);
}

#[test]
fn zut_lua_type_lists_and_fields_match_the_fork() {
    let lua = LuaExtractor::default();
    assert_eq!(lua.function_types(), ["function_declaration"]);
    assert_eq!(lua.call_types(), ["function_call"]);
    assert_eq!(lua.variable_types(), ["variable_declaration", "assignment_statement"]);
    assert!(lua.class_types().is_empty());
    assert!(lua.method_types().is_empty());
    assert!(lua.interface_types().is_empty());
    assert!(lua.struct_types().is_empty());
    assert!(lua.union_types().is_empty());
    assert!(lua.enum_types().is_empty());
    assert!(lua.enum_member_types().is_empty());
    assert!(lua.type_alias_types().is_empty());
    assert!(lua.field_types().is_empty());
    assert!(lua.property_types().is_empty());
    assert!(lua.import_types().is_empty());
    assert!(lua.instantiation_types().is_empty());
    assert!(lua.package_types().is_empty());
    assert_eq!((lua.name_field(), lua.body_field(), lua.params_field()), ("name", "body", "parameters"));
}
