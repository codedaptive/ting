// codechi:test zit
//! Fork kotlin.ts:264-280, 436-437, 571 at 4fdda779, Kotlin extractor mappings.

use super::KotlinExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn zut_kotlin_grammar_and_declaration_mappings() {
    let k = KotlinExtractor;
    assert_eq!(k.grammar(), ::kernel::langs::grammar_for("kotlin").unwrap());
    assert_eq!(k.language(), Language::Kotlin);
    assert_eq!(k.function_types(), &["function_declaration"]);
    assert_eq!(k.class_types(), &["class_declaration"]);
    assert_eq!(k.method_types(), &["function_declaration"]);
    assert_eq!(k.interface_types(), &[] as &[&str]);
    assert_eq!(k.struct_types(), &[] as &[&str]);
    assert_eq!(k.enum_types(), &[] as &[&str]);
    assert_eq!(k.enum_member_types(), &["enum_entry"]);
    assert_eq!(k.type_alias_types(), &["type_alias"]);
    assert_eq!(k.import_types(), &["import_header"]);
    assert_eq!(k.call_types(), &["call_expression"]);
    assert_eq!(k.variable_types(), &["property_declaration"]);
    assert_eq!(k.field_types(), &["property_declaration"]);
    assert_eq!(k.package_types(), &["package_header"]);
    assert_eq!(k.name_field(), "simple_identifier");
    assert_eq!(k.body_field(), "function_body");
    assert_eq!(k.params_field(), "function_value_parameters");
    assert_eq!(k.return_field(), "type");
    assert_eq!(k.options().extra_class_types, &["object_declaration"]);
}
