//! `is_rust_name_from_std`: was a bare Rust name brought in from the standard library?

use resolve_rust_roots::rust_crate_root_module;
use resolve_rust_modules::rust_module_at;
use resolve_rust_roots::rust_ref_offset;
use resolve_rust_modules::rust_submodule;
use resolve_rust_items::rust_visible_use_at;
use resolve_rust_context::rust_uses_of;
use resolve_scope_data::RustUsePath;
use resolve_rust_uses::RUST_STD_ROOTS;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

/// Whether the bare Rust name where `r` is was brought in from the standard library (the fork's `isRustNameFromStd`):
/// by the `use` that binds it there, or with none, the file's last `use` of it; unless the crate holds a module by the
/// root's name, which a 2015 path names (`use core::Thing;` with a `mod core;`).
pub fn is_rust_name_from_std(r: &UnresolvedRef, cx: RustCx) -> bool {
    let name = r.reference_name.as_str();
    let uses = rust_uses_of(&r.file_path, cx);
    let std: Option<RustUsePath> = match rust_visible_use_at(name, &r.file_path, rust_ref_offset(r, cx), cx) {
        Some(visible) if !visible.paths.is_empty() => return false,
        Some(visible) => visible.std.last().cloned(),
        None => {
            let mut all: Vec<&RustUsePath> = uses.paths.get(name).into_iter().flatten().collect();
            all.extend(uses.std_paths.get(name).into_iter().flatten());
            all.sort_by_key(|p| p.at);
            let last = all.last().copied().cloned();
            if !last.as_ref().is_some_and(|p| RUST_STD_ROOTS.contains(&p.segs[0].as_str())) {
                return false;
            }
            last
        }
    };
    let Some(std) = std.filter(|p| p.segs.len() >= 2) else {
        return false;
    };
    let root = &std.segs[0];
    let local = rust_submodule(&rust_module_at(&r.file_path, std.at, cx), root, cx, 0);
    let crate_root = rust_crate_root_module(&r.file_path, cx);
    local.is_none() && crate_root.is_none_or(|m| rust_submodule(&m, root, cx, 0).is_none())
}
