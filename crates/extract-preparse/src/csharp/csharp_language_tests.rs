// codechi:test zit
use super::CsharpExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

#[test]
fn zut_csharp_grammar_and_mappings() {
    let c = CsharpExtractor;
    assert_eq!(c.grammar(), ::kernel::langs::grammar_for("csharp").unwrap());
    assert_eq!(c.language(), Language::Csharp);
    assert_eq!(c.class_types(), &["class_declaration", "record_declaration"]);
    assert_eq!(c.method_types(), &["method_declaration", "constructor_declaration"]);
    assert_eq!(c.interface_types(), &["interface_declaration"]);
    assert_eq!(c.struct_types(), &["struct_declaration", "record_struct_declaration"]);
    assert_eq!(c.enum_types(), &["enum_declaration"]);
    assert_eq!(c.enum_member_types(), &["enum_member_declaration"]);
    assert_eq!(c.package_types(), &["file_scoped_namespace_declaration"]);
    assert_eq!(c.import_types(), &["using_directive"]);
    assert_eq!(c.call_types(), &["invocation_expression"]);
    assert_eq!(c.variable_types(), &["local_declaration_statement"]);
    assert_eq!(c.field_types(), &["field_declaration"]);
    assert_eq!(c.property_types(), &["property_declaration"]);
    assert_eq!(c.name_field(), "name");
    assert_eq!(c.body_field(), "body");
    assert_eq!(c.params_field(), "parameters");
    assert_eq!(c.return_field(), "type");
}
