//! `rust_bare_type_candidates`: a bare type's own-file, external-use, glob, std and proximity order.

use crate::rust_is_std_type::rust_is_std_type;
use resolve_rust_items::rust_glob_scope;
use resolve_rust_layout::rust_module_dir;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

/// Candidate nodes and whether the name instead belongs to an outside crate.
pub(crate) fn rust_bare_type_candidates(
    mut nodes: Vec<Node>,
    name: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> (Vec<Node>, bool) {
    let same: Vec<_> = nodes
        .iter()
        .filter(|n| n.file_path == r.file_path)
        .cloned()
        .collect();
    if !same.is_empty() {
        return (same, false);
    }
    let uses = rust_uses_of(&r.file_path, cx);
    if uses.external.contains(name) && !uses.bound.contains(name) {
        return (vec![], true);
    }
    let globbed: Vec<_> = nodes
        .iter()
        .filter(|n| rust_glob_scope(name, n, &uses, r, cx))
        .cloned()
        .collect();
    if !globbed.is_empty() {
        return (globbed, false);
    }
    if rust_is_std_type(name) {
        return (vec![], true);
    }
    let dir = r.file_path.rsplit_once('/').map_or("", |p| p.0);
    let near: Vec<_> = nodes
        .iter()
        .filter(|n| {
            r.file_path
                .starts_with(&format!("{}/", rust_module_dir(&n.file_path)))
                || n.file_path.rsplit_once('/').map_or("", |p| p.0) == dir
        })
        .cloned()
        .collect();
    if !near.is_empty() {
        nodes = near;
    }
    (nodes, false)
}
