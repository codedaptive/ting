// codechi:test zit
//! Fork c-cpp.ts:565-629 at 4fdda779, C extractor mappings.

use super::CExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn c_grammar_and_declaration_mappings() {
    let c = CExtractor;
    assert_eq!(c.grammar(), ::kernel::langs::grammar_for("c").unwrap());
    assert_eq!(c.language(), Language::C);
    assert_eq!(c.function_types(), &["function_definition"]);
    assert_eq!(c.class_types(), &[] as &[&str]);
    assert_eq!(c.method_types(), &[] as &[&str]);
    assert_eq!(c.struct_types(), &["struct_specifier"]);
    assert_eq!(c.union_types(), &["union_specifier"]);
    assert_eq!(c.enum_types(), &["enum_specifier"]);
    assert_eq!(c.enum_member_types(), &["enumerator"]);
    assert_eq!(c.type_alias_types(), &["type_definition"]);
    assert_eq!(c.import_types(), &["preproc_include"]);
    assert_eq!(c.call_types(), &["call_expression"]);
    assert_eq!(c.variable_types(), &["declaration"]);
    assert_eq!(c.name_field(), "declarator");
}
