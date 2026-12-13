//! `rust_owned_methods`: methods of the looked-up type, excluding trait declarations and namesake owners.

use crate::rust_methods_named::rust_methods_named;
use crate::rust_trait_of::rust_trait_of;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

pub fn rust_owned_methods(
    name: &str,
    method: &str,
    types: &[Node],
    r: &UnresolvedRef,
    cx: RustCx,
) -> Vec<Node> {
    let matches = rust_methods_named(name, method, cx)
        .into_iter()
        .filter(|m| rust_trait_of(m, cx).is_none());
    let owners: Vec<&Node> = types
        .iter()
        .filter(|n| matches!(n.kind, NodeKind::Struct | NodeKind::Enum | NodeKind::Union))
        .collect();
    let namesakes = cx
        .ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            n.language == Language::Rust
                && matches!(n.kind, NodeKind::Struct | NodeKind::Enum | NodeKind::Union)
        })
        .count();
    matches
        .filter(|m| {
            if owners.is_empty()
                || namesakes <= owners.len()
                || owners.iter().any(|t| t.file_path == m.file_path)
            {
                return true;
            }
            let at = rust_scopes_of(&m.file_path, cx)
                .map_or(0, |s| rust_node_offset(m, &s.line_starts, cx));
            rust_type_lookup(name, &[], &m.file_path, at, r, cx)
                .0
                .iter()
                .any(|n| owners.iter().any(|t| t.id == n.id))
        })
        .collect()
}
