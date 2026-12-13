//! TypeScript and TSX grammar mappings, fork 4fdda779 languages/typescript.ts:185-212, 242-243.

use super::TypeScriptExtractor;
use ::shared::Language;
use extract_base_context::{LanguageExtractor, LanguageHooks, MetadataHooks};

impl LanguageExtractor for TypeScriptExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        let name = if self.language == Language::Tsx { "tsx" } else { "typescript" };
        ::kernel::langs::grammar_for(name).unwrap_or_else(|| panic!("{name} grammar must be registered"))
    }
    fn language(&self) -> Language {
        self.language
    }
    fn function_types(&self) -> &'static [&'static str] {
        &[
            "function_declaration",
            "generator_function_declaration",
            "arrow_function",
            "function_expression",
            "generator_function",
        ]
    }
    // `class` is a class expression: a named one is a class, an anonymous one is passed over by the walker.
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration", "abstract_class_declaration", "class"]
    }
    // `method_signature` is an interface's or type literal's method.
    fn method_types(&self) -> &'static [&'static str] {
        &[
            "method_definition",
            "public_field_definition",
            "method_signature",
            "abstract_method_signature",
        ]
    }
    fn property_types(&self) -> &'static [&'static str] {
        &["property_signature"]
    }
    fn interface_types(&self) -> &'static [&'static str] {
        &["interface_declaration"]
    }
    fn enum_types(&self) -> &'static [&'static str] {
        &["enum_declaration"]
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        &["property_identifier", "enum_assignment"]
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        &["type_alias_declaration"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["import_statement"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["lexical_declaration", "variable_declaration"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
