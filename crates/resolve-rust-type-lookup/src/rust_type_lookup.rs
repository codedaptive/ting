//! `rust_type_lookup`: project types a written name can mean, and authoritative outside types.

use crate::rust_bare_type_candidates::rust_bare_type_candidates;
use resolve_rust_types::rust_is_primitive_type;
use crate::rust_is_std_type::rust_is_std_type;
use crate::rust_path_type_candidates::rust_path_type_candidates;
use crate::rust_type_path::rust_type_path;
use resolve_rust_context::rust_dependency_crates;
use resolve_rust_context::rust_project_crates;
use resolve_rust_items::is_rust_item_visible_from;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;

/// Nodes, outside flag, undeclared flag and the use's original name (fork `rustTypeLookup`).
pub fn rust_type_lookup(
    name: &str,
    path: &[String],
    file: &str,
    at: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> (Vec<Node>, bool, bool, String) {
    let (segments, real, via_use) = rust_type_path(name, path, file, at, cx);
    let crates = rust_project_crates(cx);
    let outside = segments.first().is_some_and(|s| {
        matches!(s.as_str(), "std" | "core" | "alloc")
            || (!crates.contains(s) && rust_dependency_crates(cx).contains(s))
    }) || (segments.is_empty() && rust_is_primitive_type(&real));
    if outside {
        return (vec![], true, false, real);
    }
    let all: Vec<_> = cx
        .ctx
        .get_nodes_by_name(&real)
        .into_iter()
        .filter(|n| {
            n.language == Language::Rust
                && matches!(
                    n.kind,
                    NodeKind::Struct
                        | NodeKind::Enum
                        | NodeKind::Union
                        | NodeKind::TypeAlias
                        | NodeKind::Trait
                )
        })
        .collect();
    if all.is_empty() {
        let outside = segments.is_empty() && rust_is_std_type(&real);
        return (vec![], outside, !outside, real);
    }
    let mut site = r.clone();
    site.file_path = file.to_string();
    let mut nodes: Vec<_> = all
        .into_iter()
        .filter(|n| is_rust_item_visible_from(n, &site, cx))
        .collect();
    if !segments.is_empty() {
        nodes = rust_path_type_candidates(nodes, &segments, &real, file, at, cx);
    }
    if segments.is_empty() && !via_use {
        let (nodes, outside) = rust_bare_type_candidates(nodes, &real, &site, cx);
        return (nodes, outside, false, real);
    }
    (nodes, false, false, real)
}
