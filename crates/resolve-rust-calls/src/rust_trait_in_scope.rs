//! `rust_trait_in_scope`: project trait impls are callable where their trait is in scope.
//!
//! A glob counts by name (the fork's `isRustTraitInScope`, name-matcher.ts:11567-11577; `rustGlobCovers` :10818-10825): a glob over the trait
//! file's module, or `use super::*`, which brings in every project trait of the name declared in the call file's
//! directory or its parent directory, whether or not the parent module sees it.

use resolve_rust_context::rust_project_crates;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

pub(crate) fn rust_trait_in_scope(
    name: &str,
    r: &UnresolvedRef,
    target: &Node,
    cx: RustCx,
) -> bool {
    if r.file_path == target.file_path {
        return true;
    }
    let traits: Vec<Node> = cx
        .ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| n.language == Language::Rust && n.kind == NodeKind::Trait)
        .collect();
    if traits.iter().any(|t| t.file_path == r.file_path) {
        return true;
    }
    let uses = rust_uses_of(&r.file_path, cx);
    if uses.names.contains(name) {
        return true;
    }
    let crates = rust_project_crates(cx);
    if uses
        .globs
        .iter()
        .any(|g| matches!(g.as_str(), "prelude" | "crate") || crates.contains(g))
    {
        return true;
    }
    traits
        .iter()
        .any(|t| resolve_rust_items::rust_glob_covers(&uses, t, r))
}
