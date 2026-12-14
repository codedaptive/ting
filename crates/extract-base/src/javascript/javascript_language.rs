//! JavaScript and JSX grammar mappings, fork 4fdda779 languages/javascript.ts:5-20, 32, 61.

use super::JavaScriptExtractor;
use crate::typescript::kinds;
use ::shared_model::Language;
use crate::context::{LanguageExtractor, LanguageHooks, MetadataHooks};

impl LanguageExtractor for JavaScriptExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        ::kernel::langs::grammar_for("javascript").unwrap_or_else(|| panic!("javascript grammar must be registered"))
    }
    fn language(&self) -> Language {
        self.language
    }
    fn function_types(&self) -> &'static [&'static str] {
        kinds::FUNCTION
    }
    // `class` is a class expression, a class when it is named, as in TypeScript.
    fn class_types(&self) -> &'static [&'static str] {
        &["class_declaration", "class"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["method_definition", "field_definition"]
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
