//! `rust_inherent_methods`: prefer inherent methods only in a mixed pool with at most one declared Rust type.

use ::resolve_base::context::ResolutionContext;
use resolve_rust_modules::is_rust_module_item_kind;
use resolve_rust_context::is_rust_trait_impl_method;
use resolve_rust_context::RustCx;
use resolve_rust_context::RustMemo;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// Preserves discovery order and leaves duplicate type names and unmixed pools alone. Function-reference ambiguity
/// and same-file preference are evaluated by the caller after this fork Rust-specific narrowing.
pub(crate) fn rust_inherent_methods(
    matches: Vec<Node>,
    type_name: &str,
    language: Language,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    if language != Language::Rust || matches.len() <= 1 {
        return matches;
    }
    let memo = RustMemo::default();
    let inherent: Vec<_> = matches
        .iter()
        .filter(|m| !is_rust_trait_impl_method(m, RustCx { ctx, memo: &memo }))
        .cloned()
        .collect();
    if inherent.is_empty() || inherent.len() == matches.len() {
        return matches;
    }
    let declared = ctx
        .get_nodes_by_name(type_name)
        .iter()
        .filter(|n| {
            n.language == Language::Rust
                && is_rust_module_item_kind(n.kind)
                && !matches!(
                    n.kind,
                    NodeKind::Function | NodeKind::Variable | NodeKind::Constant
                )
        })
        .count();
    if declared <= 1 {
        inherent
    } else {
        matches
    }
}
