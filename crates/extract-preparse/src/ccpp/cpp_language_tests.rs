// codechi:test zit
//! Fork c-cpp.ts:2972-3093 at 4fdda779, C++ extractor mappings.

use super::CppExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn cpp_grammar_and_declaration_mappings() {
    let cpp = CppExtractor;
    assert_eq!(cpp.grammar(), ::kernel::langs::grammar_for("cpp").unwrap());
    assert_eq!(cpp.language(), Language::Cpp);
    assert_eq!(cpp.function_types(), &["function_definition"]);
    assert_eq!(cpp.class_types(), &["class_specifier"]);
    assert_eq!(cpp.method_types(), &["function_definition", "field_declaration"]);
    assert_eq!(cpp.struct_types(), &["struct_specifier"]);
    assert_eq!(cpp.union_types(), &["union_specifier"]);
    assert_eq!(cpp.enum_types(), &["enum_specifier"]);
    assert_eq!(cpp.enum_member_types(), &["enumerator"]);
    assert_eq!(cpp.type_alias_types(), &["type_definition", "alias_declaration"]);
    assert_eq!(cpp.import_types(), &["preproc_include"]);
    assert_eq!(cpp.call_types(), &["call_expression"]);
    assert_eq!(cpp.variable_types(), &["declaration"]);
    assert_eq!(cpp.name_field(), "declarator");
    assert!(cpp.options().skip_bodiless_class);
}
