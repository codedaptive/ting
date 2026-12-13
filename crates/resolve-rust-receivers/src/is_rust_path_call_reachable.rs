//! `is_rust_path_call_reachable`: an outside type path reaches only impls for that type or trait.

use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_impls::rust_trait_impl_header;
use resolve_base_cache::owned_captures;
use resolve_rust_types::rust_path_head;
use resolve_rust_type_lookup::rust_type_lookup;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

pub fn is_rust_path_call_reachable(target: &Node, r: &UnresolvedRef, cx: RustCx) -> bool {
    let segs: Vec<String> = r.reference_name.split("::").map(String::from).collect();
    if segs.len() < 2
        || segs
            .iter()
            .any(|s| owned_captures(r"^[A-Za-z_]\w*$", s).is_none())
    {
        return true;
    }
    let ty = &segs[segs.len() - 2];
    if !ty.starts_with(char::is_uppercase) || ty == "Self" {
        return true;
    }
    let Some(real) = crate::rust_outside_path_type::rust_outside_path_type(ty, &segs[..segs.len() - 2], r, cx) else {
        return true;
    };
    let Some(h) = rust_trait_impl_header(target, cx) else {
        return false;
    };
    if h.trait_name == real {
        return true;
    }
    h.self_ty == real && names_no_project_type(target, &h.self_text, r, cx)
}

/// Whether the impl's written self type, read where the impl is, is outside or no project struct, enum or union; an
/// unreadable self type counts as outside.
fn names_no_project_type(target: &Node, self_text: &str, r: &UnresolvedRef, cx: RustCx) -> bool {
    let Some((path, name, _)) = rust_path_head(self_text.trim_start_matches('&').trim_start())
    else {
        return true;
    };
    let at = rust_scopes_of(&target.file_path, cx)
        .map_or(0, |s| rust_node_offset(target, &s.line_starts, cx));
    let lookup = rust_type_lookup(&name, &path, &target.file_path, at, r, cx);
    lookup.1
        || !lookup
            .0
            .iter()
            .any(|n| matches!(n.kind, NodeKind::Struct | NodeKind::Enum | NodeKind::Union))
}
