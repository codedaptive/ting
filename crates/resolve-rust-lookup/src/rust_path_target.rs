//! `rust_path_target`: the item a Rust path names, walking the modules as Rust does.

use resolve_rust_scope::rust_local_use_path;
use crate::rust_path_item::rust_path_item;
use crate::rust_typed_owner::rust_typed_owner;
use crate::typed_owner::TypedOwner;
use resolve_rust_modules::rust_module_at;
use resolve_rust_roots::rust_ref_offset;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::EdgeKind;
use shared_model::Node;
use shared_model::ReferenceKind;

fn is_bare(head: &str) -> bool {
    !matches!(head, "crate" | "self" | "super")
}

/// A segment a path can hold: a letter or `_`, then letters, digits or `_` (name-matcher.ts:11174).
fn is_ident(s: &str) -> bool {
    s.bytes().next().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

/// The item a Rust path written in `r`'s file names (the fork's `rustPathTarget`, name-matcher.ts:11172-11258):
/// `crate::util::take`, `super::Item` (from an inline `mod tests { }` too), `util::take` through a module a `use` binds,
/// a project crate's by its name; walking the modules from the one the path is written in, else, as a 2015 path, from
/// its crate's root, to what the last module declares, passes on or globs in: a function, a type, a trait, a module's
/// `const` or `static`, and in a `use` (an `imports` reference) an enum's variant. A call through a type its path or a
/// `use` names (`crate::content::Store::put()`, `Storage::row_store()` under `use crate::storage::Storage;`; Rust names
/// its modules in snake_case, its types in CamelCase) is to that type's associated item or variant
/// (`rust_type_member`). A head a block's `use` binds is the path that `use` names (`rust_local_use_path`). `None` when
/// the path names no module the project holds, or one holding nothing by that name; through a type outside a call, or
/// through `Self`, or through a type no project `use` binds where it is written alone; for one whose head a `use` takes
/// from the standard library (`fs::read` under `use std::fs;`), whatever module of that name the project has; and for
/// a head a `mod` in a block around it declares.
pub fn rust_path_target(r: &UnresolvedRef, cx: RustCx) -> Option<Node> {
    let name = r.reference_name.strip_prefix("::").unwrap_or(&r.reference_name);
    let mut segs: Vec<String> = name.split("::").map(String::from).collect();
    if segs.len() < 2 || !segs.iter().all(|s| is_ident(s)) {
        return None;
    }
    let variants = r.reference_kind == ReferenceKind::Edge(EdgeKind::Imports);
    let offset = rust_ref_offset(r, cx);
    // name-matcher.ts:11182-11185: a path through a type is a call's alone, never `Self`'s, and a type written alone
    // must be one a project `use` binds there (`rust_typed_owner`).
    let TypedOwner { typed, lone_type, owner_use } = rust_typed_owner(&segs, variants, offset, r, cx)?;
    let from = rust_module_at(&r.file_path, offset, cx);
    if is_bare(&segs[0]) {
        // name-matcher.ts:11189-11222: a block-local `use` of the head, never for a type written alone.
        segs = rust_local_use_path(segs, &r.file_path, offset, from.block, !variants && !lone_type, cx)?;
    }
    // name-matcher.ts:11225-11227: a type a `use` binds is that `use`'s, wherever it is written.
    let scope = owner_use
        .and_then(|u| u.paths.first().map(|p| format!("{}\0{}", u.block.map_or(-1, |b| b as i64), p.at)))
        .unwrap_or_default();
    let block = from.block.map_or(-1, |b| b as i64);
    let key = format!("{}\0{block}\0{}\0{scope}\0{}", r.file_path, u8::from(variants), segs.join("::"));
    if let Some(hit) = cx.memo.path_targets.get(&key) {
        return hit.and_then(|id| cx.ctx.get_node_by_id(&id));
    }
    // name-matcher.ts:11231-11255: the item the walked path names (`rust_path_item`).
    let target = rust_path_item(&segs, typed, variants, offset, r, cx);
    cx.memo.path_targets.put(key, target.as_ref().map(|t| t.id.clone()));
    target
}
