//! `rust_outside_type_call`: outside values reach project traits, never project namesake types.

use crate::rust_methods_named::rust_methods_named;
use crate::rust_pick_method::rust_pick_method;
use crate::rust_provided_method::rust_provided_method;
use crate::rust_specialized::rust_specialized;
use crate::rust_trait_in_scope::rust_trait_in_scope;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_impls::rust_trait_impl_header;
use resolve_rust_types::rust_path_head;
use resolve_rust_type_lookup::rust_std_methods;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_context::RustCx;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::NodeKind;

pub fn rust_outside_type_call(
    name: &str,
    args: &str,
    by_ref: bool,
    method: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<ResolvedRef> {
    if rust_std_methods(name, method, false) {
        return None;
    }
    let methods = rust_methods_named(name, method, cx)
        .into_iter()
        .filter(|m| {
            let Some(h) = rust_trait_impl_header(m, cx) else {
                return false;
            };
            if h.self_ty != name
                || !cx
                    .ctx
                    .get_nodes_by_name(&h.trait_name)
                    .iter()
                    .any(|t| t.language == Language::Rust && t.kind == NodeKind::Trait)
                || !rust_trait_in_scope(&h.trait_name, r, m, cx)
            {
                return false;
            }
            let Some(scopes) = rust_scopes_of(&m.file_path, cx) else {
                return false;
            };
            let start = scopes
                .line_starts
                .get(usize::try_from(m.start_line.saturating_sub(1)).unwrap_or(0))
                .copied()
                .unwrap_or(0);
            let end = scopes
                .line_starts
                .get(usize::try_from(m.end_line).unwrap_or(0))
                .copied()
                .unwrap_or(scopes.code.len());
            let body = scopes.code.get(start..end).unwrap_or_default();
            if body.contains(&format!("Self::{method}("))
                || body.contains(&format!("{name}::{method}("))
            {
                return false;
            }
            let text = h
                .self_text
                .trim_start_matches('&')
                .trim_start()
                .trim_start_matches("mut ");
            let Some((path, head, _)) = rust_path_head(text) else {
                return true;
            };
            let lookup = rust_type_lookup(
                &head,
                &path,
                &m.file_path,
                rust_node_offset(m, &scopes.line_starts, cx),
                r,
                cx,
            );
            lookup.1
                || !lookup
                    .0
                    .iter()
                    .any(|n| matches!(n.kind, NodeKind::Struct | NodeKind::Enum | NodeKind::Union))
        })
        .collect();
    let mut methods = rust_specialized(methods, args, cx);
    if methods.len() > 1 {
        let matching: Vec<_> = methods
            .iter()
            .filter(|m| {
                rust_trait_impl_header(m, cx)
                    .is_some_and(|h| h.self_text.starts_with('&') == by_ref)
            })
            .cloned()
            .collect();
        if !matching.is_empty() {
            methods = matching;
        }
        let first = rust_trait_impl_header(&methods[0], cx)?;
        if methods.iter().any(|m| {
            rust_trait_impl_header(m, cx).is_none_or(|h| {
                h.trait_name != first.trait_name || h.trait_args != first.trait_args
            })
        }) {
            return None;
        }
    }
    if !methods.is_empty() {
        return rust_pick_method(&methods, &[], r, 0.85, cx);
    }
    rust_provided_method(Some(name), &[], &[], method, r, cx).flatten()
}
