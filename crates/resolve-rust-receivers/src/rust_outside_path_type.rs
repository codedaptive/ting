//! `rust_outside_path_type`: the outside type's original name through a written path or a use alias.

use resolve_rust_lookup::rust_use_path;
use resolve_rust_context::rust_dependency_crates;
use resolve_rust_context::rust_project_crates;
use resolve_rust_roots::rust_ref_offset;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

pub(crate) fn rust_outside_path_type(
    ty: &str,
    written: &[String],
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<String> {
    let mut path = written.to_vec();
    let mut real = ty.to_string();
    if path.is_empty() {
        let bound = rust_use_path(ty, &r.file_path, Some(rust_ref_offset(r, cx)), cx)
            .filter(|p| p.len() > 1)?;
        let (last, head) = bound.split_last()?;
        real = last.clone();
        path = head.to_vec();
    } else if let Some(bound) =
        rust_use_path(&path[0], &r.file_path, Some(rust_ref_offset(r, cx)), cx)
    {
        path.splice(..1, bound);
    }
    let root = path.first()?;
    (matches!(root.as_str(), "std" | "core" | "alloc")
        || (!rust_project_crates(cx).contains(root) && rust_dependency_crates(cx).contains(root)))
    .then_some(real)
}
