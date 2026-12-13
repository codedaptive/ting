//! `gate_dart_self_reference`: a Dart type reference never links its own source.

use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::ReferenceKind;

/// Drops a Dart `references` answer whose target is the reference's own source (fork `index.ts:1632-1636`, #2327): a
/// class whose field holds its own type (`class Node { Node? next; }`) names itself, a self-edge that says nothing.
/// Calls, and every other language, pass unchanged.
pub fn gate_dart_self_reference(found: Option<ResolvedRef>, r: &UnresolvedRef) -> Option<ResolvedRef> {
    found.filter(|f| {
        r.language != Language::Dart
            || r.reference_kind != ReferenceKind::Edge(EdgeKind::References)
            || f.target_node_id != r.from_node_id
    })
}
