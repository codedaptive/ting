//! Read dependency addresses and provider selections from HCL expressions.

mod collect_references;
pub use collect_references::collect_references;
mod emit_ref_from_variable_expr;
use emit_ref_from_variable_expr::emit_ref_from_variable_expr;
mod qualify_reference;
use qualify_reference::qualify_reference;
mod named_child_of_kind;
pub use named_child_of_kind::named_child_of_kind;
mod provider_selection_from_expr;
pub use provider_selection_from_expr::provider_selection_from_expr;

/// Load the vendored grammar used by the walker.
pub fn terraform_grammar() -> tree_sitter::Language {
    // SAFETY: `tree_sitter_terraform` is the C entry point of the grammar kernel-grammars compiles and links; it
    // takes no arguments and returns the static `TSLanguage` its generated parser defines.
    unsafe { ::tree_sitter_language::LanguageFn::from_raw(::kernel_grammars::tree_sitter_terraform) }.into()
}
