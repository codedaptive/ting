//! TypeScript and TSX grammar mappings, fork 4fdda779 languages/typescript.ts:185-212, 242-243.

use super::{kinds, TypeScriptExtractor};
use ::shared_model::Language;
use crate::context::{LanguageExtractor, LanguageHooks, MetadataHooks};

impl LanguageExtractor for TypeScriptExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        let name = if self.language == Language::Tsx { "tsx" } else { "typescript" };
        ::kernel::langs::grammar_for(name).unwrap_or_else(|| panic!("{name} grammar must be registered"))
    }
    fn language(&self) -> Language {
        self.language
    }
    fn function_types(&self) -> &'static [&'static str] {
        kinds::FUNCTION
    }
    // `class` is a class expression: a named one is a class, an anonymous one is passed over by the walker.
    fn class_types(&self) -> &'static [&'static str] {
        kinds::CLASS
    }
    // `method_signature` is an interface's or type literal's method.
    fn method_types(&self) -> &'static [&'static str] {
        kinds::METHOD
    }
    fn property_types(&self) -> &'static [&'static str] {
        kinds::PROPERTY
    }
    fn interface_types(&self) -> &'static [&'static str] {
        kinds::INTERFACE
    }
    fn enum_types(&self) -> &'static [&'static str] {
        kinds::ENUM
    }
    fn enum_member_types(&self) -> &'static [&'static str] {
        kinds::ENUM_MEMBER
    }
    fn type_alias_types(&self) -> &'static [&'static str] {
        kinds::TYPE_ALIAS
    }
    fn import_types(&self) -> &'static [&'static str] {
        kinds::IMPORT
    }
    fn call_types(&self) -> &'static [&'static str] {
        kinds::CALL
    }
    fn variable_types(&self) -> &'static [&'static str] {
        kinds::VARIABLE
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
