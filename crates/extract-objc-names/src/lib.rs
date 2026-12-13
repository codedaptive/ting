//! Read Objective-C selectors, property names and method return types.

mod objc_method_name;
pub use objc_method_name::objc_method_name;
mod objc_message_selector;
pub use objc_message_selector::objc_message_selector;
mod objc_property_name;
pub use objc_property_name::objc_property_name;
mod objc_return_type;
pub use objc_return_type::objc_return_type;

/// Load the vendored grammar used by the walker.
pub fn objc_grammar() -> tree_sitter::Language {
    // SAFETY: `tree_sitter_objc` is the C entry point of the grammar kernel-grammars compiles and links; it takes
    // no arguments and returns the static `TSLanguage` its generated parser defines.
    unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_objc) }.into()
}
