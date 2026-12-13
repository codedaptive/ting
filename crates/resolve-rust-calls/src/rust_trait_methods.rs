//! `rust_trait_methods`: a trait's declaration, then its supertraits' declarations.

use crate::rust_trait_of::rust_trait_of;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_tokens::split_rust_top_level;
use resolve_rust_types::rust_name_captures;
use resolve_rust_types::rust_path_head;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

pub fn rust_trait_methods(
    traits: &[Node],
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Vec<Node> {
    let mut found = Vec::new();
    for t in traits {
        if let Some(own) = cx.ctx.get_nodes_by_name(method).into_iter().find(|m| {
            m.language == Language::Rust
                && m.kind == NodeKind::Method
                && rust_trait_of(m, cx).is_some_and(|n| n.id == t.id)
        }) {
            found.push(own);
            continue;
        }
        if depth >= 4 {
            continue;
        }
        let Some(scopes) = rust_scopes_of(&t.file_path, cx) else {
            continue;
        };
        let at = rust_node_offset(t, &scopes.line_starts, cx);
        let text = scopes.code.get(at..).unwrap_or_default();
        let Some(header) = rust_name_captures(&t.name, text, |name| {
            format!(
                r"\btrait\s+{name}\b\s*(?:<(?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*>)?\s*:([^{{;]*?)(?:\bwhere\b[^{{]*)?\{{"
            )
        }) else {
            continue;
        };
        for b in split_rust_top_level(&header[1], b'+') {
            if b.starts_with('\'') {
                continue;
            }
            if let Some((path, name, _)) = rust_path_head(b) {
                let supers: Vec<Node> = rust_type_lookup(&name, &path, &t.file_path, at, r, cx)
                    .0
                    .into_iter()
                    .filter(|n| n.kind == NodeKind::Trait)
                    .collect();
                found.extend(rust_trait_methods(&supers, method, r, cx, depth + 1));
            }
        }
    }
    found
}
