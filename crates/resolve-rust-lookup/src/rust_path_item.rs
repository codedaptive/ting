//! `rust_path_item`: the item a Rust path's segments name, through its type for a typed path.

use std::collections::HashSet;

use crate::rust_type_member::rust_type_member;
use resolve_rust_roots::rust_crate_root_module;
use resolve_rust_modules::rust_module_at;
use resolve_rust_items::rust_use_items_at;
use resolve_rust_items::rust_use_path_items;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

/// Kinds a path to a module's item names: a module-level `const` or `static` (extracted as a variable) too, never a
/// method; the module's own items only, so never an impl's `const` (name-matcher.ts:11145-11150).
fn is_path_item_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Function
            | NodeKind::Struct
            | NodeKind::Union
            | NodeKind::Enum
            | NodeKind::Trait
            | NodeKind::TypeAlias
            | NodeKind::Constant
            | NodeKind::Variable
    )
}

/// The items `path`, written at `offset` of `r`'s file, names (name-matcher.ts:11231-11246; the walk's module is
/// rebuilt here from `offset` because `RustModule` is not re-exported by `rust::modules`): one segment, what the
/// `use`s binding it there name; else the walk from the module it is written in, and for a bare head (not `crate`,
/// `self` or `super`) the walk from its crate's root when that finds nothing, unless the module declares the head with
/// a `#[path]` of its own.
fn named(path: &[String], offset: usize, r: &UnresolvedRef, cx: RustCx) -> Option<Vec<Node>> {
    if let [alone] = path {
        let ids = rust_use_items_at(alone, r, cx)?;
        return Some(ids.iter().filter_map(|id| cx.ctx.get_node_by_id(id)).collect());
    }
    let from = rust_module_at(&r.file_path, offset, cx);
    let items = rust_use_path_items(path, &from, cx, &mut HashSet::new());
    if items.is_some()
        || matches!(path[0].as_str(), "crate" | "self" | "super")
        || rust_uses_of(&from.file, cx).path_mods.contains(&path[0])
    {
        return items;
    }
    let root = rust_crate_root_module(&r.file_path, cx)?;
    rust_use_path_items(path, &root, cx, &mut HashSet::new())
}

/// The item the path `segs` (at least two segments, already expanded through block-local `use`s) names, written at
/// `offset` of `r`'s file (name-matcher.ts:11247-11255): for a `typed` path (its next-to-last segment a type) the
/// type's associated item or variant its last segment names (`rust_type_member`); else the first item of a path-item
/// kind it names, or with `variants` (a `use`'s path) an enum's variant too. `None` when the path names none.
pub(crate) fn rust_path_item(
    segs: &[String],
    typed: bool,
    variants: bool,
    offset: usize,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Node> {
    if typed {
        let (member, ty) = segs.split_last()?;
        return named(ty, offset, r, cx).unwrap_or_default().iter().find_map(|t| rust_type_member(t, member, cx));
    }
    named(segs, offset, r, cx)
        .unwrap_or_default()
        .into_iter()
        .find(|n| is_path_item_kind(n.kind) || (variants && n.kind == NodeKind::EnumMember))
}
