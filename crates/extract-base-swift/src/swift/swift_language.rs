//! Swift grammar mappings from the fork's languages/swift.ts.

use super::SwiftExtractor;
use ::shared::Language;
use extract_base_context::{LanguageExtractor, LanguageHooks, MetadataHooks};

impl LanguageExtractor for SwiftExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("swift").unwrap_or_else(|| panic!("Swift grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Swift
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_declaration"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["function_declaration"]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["protocol_declaration"]
    }
    fn struct_types(&self) -> &'static [&'static str] {
        &["struct_declaration"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_declaration"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["enum_entry"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["typealias_declaration"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["import_declaration"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["property_declaration", "constant_declaration"]
    }
    fn params_field(&self) -> &'static str {
        "parameter"
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
