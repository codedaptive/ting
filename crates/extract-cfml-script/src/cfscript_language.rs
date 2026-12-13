//! The vendored cfscript grammar and the declaration types cfscript.ts maps. `component` is both
//! `component { … }` and `interface { … }`; `classify_class` tells them apart.
//! Holds an `unsafe` block: `grammar()` calls the vendored C entry point `kernel_grammars::tree_sitter_cfscript`
//! through FFI (`LanguageFn::from_raw`), which Rust cannot check.

use super::CfscriptExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks, MetadataHooks};
use ::shared::Language;

impl LanguageExtractor for CfscriptExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        // SAFETY: `tree_sitter_cfscript` is the C entry point of the grammar kernel-grammars compiles and links; it
        // takes no arguments and returns the static `TSLanguage` its generated parser defines.
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_cfscript) }.into()
    }
    fn language(&self) -> Language {
        Language::Cfscript
    }
    fn function_types(&self) -> &'static [&'static str] {
        &["function_declaration", "function_expression", "arrow_function"]
    }
    fn class_types(&self) -> &'static [&'static str] {
        &["component"]
    }
    fn method_types(&self) -> &'static [&'static str] {
        &["function_declaration", "method_definition"]
    }
    fn import_types(&self) -> &'static [&'static str] {
        &["import_statement", "include_statement"]
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
    fn variable_types(&self) -> &'static [&'static str] {
        &["variable_declaration"]
    }
    fn property_types(&self) -> &'static [&'static str] {
        &["property_declaration"]
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
    fn metadata(&self) -> &dyn MetadataHooks {
        self
    }
}
