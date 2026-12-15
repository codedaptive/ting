//! C# grammar mappings from the fork's `csharpExtractor` (csharp.ts at 4fdda779). C# has no free functions.

use super::CsharpExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks};
use ::shared_model::Language;

impl LanguageExtractor for CsharpExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("csharp").unwrap_or_else(|| panic!("C# grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Csharp
    }
    /// `classify_class` turns a `record_declaration` with a `struct` keyword into a struct.
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration", "record_declaration"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["method_declaration", "constructor_declaration"]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["interface_declaration"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_declaration", "record_struct_declaration"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_declaration"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["enum_member_declaration"]
    }
    fn package_types(&self) -> &'static [&'static str] {
        &["file_scoped_namespace_declaration"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["using_directive"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["invocation_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["local_declaration_statement"]
    }
    fn field_types(&self) -> &'static [&'static str] {
        &["field_declaration"]
    }
    fn property_types(&self) -> &'static [&'static str] {
        &["property_declaration"]
    }
    fn name_field(&self) -> &'static str {
        "name"
    }
    fn body_field(&self) -> &'static str {
        "body"
    }
    fn params_field(&self) -> &'static str {
        "parameters"
    }
    /// The fork's `returnField`; `return_type` reads the method's `returns` field instead.
    fn return_field(&self) -> &'static str {
        "type"
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
