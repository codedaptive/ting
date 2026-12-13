//! The vendored COBOL grammar, the COBOL language and the COBOL hooks; every other setting is the trait's default.
//! Holds an `unsafe` block: `grammar()` calls the vendored C entry point `kernel_grammars::tree_sitter_cobol`
//! through FFI (`LanguageFn::from_raw`), which Rust cannot check.

use super::CobolExtractor;
use ::extract_base::tree_sitter::{LanguageExtractor, LanguageHooks};
use ::shared::Language;

impl LanguageExtractor for CobolExtractor {
    fn grammar(&self) -> ::tree_sitter::Language {
        // SAFETY: `tree_sitter_cobol` is the C entry point of the grammar kernel-grammars compiles and links; it
        // takes no arguments and returns the static `TSLanguage` its generated parser defines.
        unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_cobol) }.into()
    }
    fn language(&self) -> Language {
        Language::Cobol
    }
    fn hooks(&self) -> &dyn LanguageHooks {
        self
    }
}
