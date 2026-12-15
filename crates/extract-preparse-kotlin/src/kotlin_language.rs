//! Kotlin grammar mappings from the fork's `kotlinExtractor` (kotlin.ts:264-280, 436-437, 571 at 4fdda779).
//! Interfaces and enums share `class_declaration` and are told apart by `classify_class`.

use super::KotlinExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks, WalkerOptions};
use ::shared_model::Language;

impl LanguageExtractor for KotlinExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("kotlin").unwrap_or_else(|| panic!("Kotlin grammar must be registered"))
    }
    fn language(&self) -> Language {
        Language::Kotlin
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_declaration"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration"]
    }
    /// A function inside a class is a method.
    fn method_types(&self) -> &'static [&'static str] {
        &["function_declaration"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["enum_entry"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_alias"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["import_header"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["property_declaration"]
    }
    fn field_types(&self) -> &'static [&'static str] {
        &["property_declaration"]
    }
    fn package_types(&self) -> &'static [&'static str] {
        &["package_header"]
    }
    fn name_field(&self) -> &'static str {
        "simple_identifier"
    }
    fn body_field(&self) -> &'static str {
        "function_body"
    }
    fn params_field(&self) -> &'static str {
        "function_value_parameters"
    }
    fn return_field(&self) -> &'static str {
        "type"
    }
    fn options(&self) -> WalkerOptions {
        WalkerOptions { extra_class_types: &["object_declaration"], ..WalkerOptions::default() }
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
