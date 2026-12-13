//! The vendored cfquery grammar parses a `<cfquery>` body's `#hash#` expressions with cfscript's expression rules,
//! so `call_expression` is the one type mapped: SQL keywords and identifiers are no symbols.
//! Holds an `unsafe` block: `grammar()` calls the vendored C entry point `kernel_grammars::tree_sitter_cfquery`
//! through FFI (`LanguageFn::from_raw`), which Rust cannot check.

use super::CfqueryExtractor;
use ::extract_base::tree_sitter::LanguageExtractor;
use ::shared::Language;

impl LanguageExtractor for CfqueryExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        // SAFETY: `tree_sitter_cfquery` is the C entry point of the grammar kernel-grammars compiles and links; it
        // takes no arguments and returns the static `TSLanguage` its generated parser defines.
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_cfquery) }.into()
    }
    fn language(&self) -> Language {
        Language::Cfquery
    }
    fn call_types(&self) -> &'static [&'static str] {
        &["call_expression"]
    }
}
