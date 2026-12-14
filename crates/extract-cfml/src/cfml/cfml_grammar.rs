//! The vendored tag-based cfml grammar, which the tag walk parses with itself (it is no walker configuration).
//! Holds an `unsafe` block: it calls the vendored C entry point `kernel_grammars::tree_sitter_cfml` through FFI
//! (`LanguageFn::from_raw`), which Rust cannot check.

/// The cfml grammar handle.
pub(crate) fn cfml_grammar() -> ::tree_sitter::Language {
    // SAFETY: `tree_sitter_cfml` is the C entry point of the grammar kernel-grammars compiles and links; it takes no
    // arguments and returns the static `TSLanguage` its generated parser defines.
    unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_cfml) }.into()
}
