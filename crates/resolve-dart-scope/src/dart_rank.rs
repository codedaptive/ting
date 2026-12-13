//! `dart_rank`: the Dart ranking of exact-name candidates.

use crate::dart_import_prefix_of::dart_import_prefix_of;
use crate::is_dart_type_ref::is_dart_type_ref;
use crate::is_plain_dart_call::is_plain_dart_call;
use crate::is_receiver_less_dart_call::is_receiver_less_dart_call;
use crate::nearest_dart_members::nearest_dart_members;
use crate::prefer_own_dart_library::prefer_own_dart_library;
use resolve_name_memo::ExactNameMemo;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// The Dart branches of the ranking after every exact-name filter (fork `name-matcher.ts:14688-14689`): a bare call
/// (`dartBare`) keeps its own library's top-level declarations over imported namesakes (`prefer_own_dart_library`),
/// then the nearest members (`nearest_dart_members`); a plain type name written without an import prefix keeps its
/// own library's. Any other reference, and every other language, keeps `nodes` as they are. Lines are read through
/// `memo`.
pub fn dart_rank(nodes: Vec<Node>, r: &UnresolvedRef, ctx: &dyn ResolutionContext, memo: &ExactNameMemo) -> Vec<Node> {
    if is_plain_dart_call(r) && is_receiver_less_dart_call(r, ctx, memo) {
        return nearest_dart_members(prefer_own_dart_library(nodes, r, ctx, memo), r, ctx);
    }
    if is_dart_type_ref(r) && dart_import_prefix_of(r, ctx, memo).is_none() {
        return prefer_own_dart_library(nodes, r, ctx, memo);
    }
    nodes
}
