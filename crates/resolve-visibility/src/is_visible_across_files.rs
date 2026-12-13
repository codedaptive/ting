//! `is_visible_across_files`: visibility for callers that pass a Go memo; the function takes no Rust memo.

use crate::is_visible_target_with_rust::is_visible_target_with_rust;
use resolve_base_model::context::ResolutionContext;
use resolve_go_memo::GoMemo;
use resolve_scope_data::RustMemo;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Rejects a name match's settled target rather than promoting another candidate (fork `isVisibleAcrossFiles`).
/// The caller passes its Go memo, and a `GoMemo` reads a file's package clause once (Tessera's rule). The fuzzy
/// path passes the resolver's memo, so the clause is read once per resolver, as the fork does with its per-context
/// `GO_PACKAGE_CLAUSES` (name-matcher.ts:26365-26372). The framework pick passes a fresh memo on each call: that
/// is Tessera's exception, since `FrameworkResolver::resolve` carries no memo. The Rust memo is still empty
/// here, so typed-receiver marks are not read.
pub fn is_visible_across_files(
    candidate: &Node,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    go: &GoMemo,
) -> bool {
    is_visible_target_with_rust(candidate, r, ctx, &RustMemo::default(), go)
}
