//! `is_rust_trait_callable`: an outside trait's impl is always callable; a project trait's only where it is in scope.

use crate::rust_trait_in_scope::rust_trait_in_scope;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// Whether a call in `r`'s file can reach `sample`, a method of an impl of `trait_name` (the fork's
/// `isRustTraitCallable`, name-matcher.ts:13221-13223): the name is no Rust trait the project declares (the fork's
/// `isRustProjectNamed` with `RUST_TRAIT_KIND`, :11520-11524), so the trait is outside the
/// project, or the project trait is in scope there. The empty name of an unreadable impl header names no
/// project trait, so it is callable.
pub(crate) fn is_rust_trait_callable(
    trait_name: &str,
    r: &UnresolvedRef,
    sample: &Node,
    cx: RustCx,
) -> bool {
    !cx.ctx
        .get_nodes_by_name(trait_name)
        .iter()
        .any(|n| n.language == Language::Rust && n.kind == NodeKind::Trait)
        || rust_trait_in_scope(trait_name, r, sample, cx)
}
