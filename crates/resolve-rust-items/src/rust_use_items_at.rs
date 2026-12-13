//! `rust_use_items_at`: the ids of what the `use`s binding a name where a reference is name.

use std::sync::Arc;

use crate::rust_paths_items::rust_paths_items;
use resolve_rust_roots::rust_ref_offset;
use crate::rust_use_items::rust_use_items;
use crate::rust_visible_use_at::rust_visible_use_at;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

/// The ids of what the `use`s binding `name` where `r` is name (the fork's `rustUseItemsAt`): `fn first() { use
/// crate::util::take; take() }` reaches util's `take`, the next function's `use crate::a::take;` a's. Empty for a name
/// only the standard library's `use` binds there. Where no `use` binds it, those of the whole file (`rust_use_items`),
/// as for a reference no scope reads.
pub fn rust_use_items_at(
    name: &str,
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<Arc<Vec<String>>> {
    let Some(visible) = rust_visible_use_at(name, &r.file_path, rust_ref_offset(r, cx), cx) else {
        return rust_use_items(name, &r.file_path, cx);
    };
    let Some(first) = visible.paths.first() else {
        return Some(Arc::new(Vec::new()));
    };
    let block = visible.block.map_or(-1, |b| b as i64);
    let key = format!("visible\0{}\0{name}\0{block}\0{}", r.file_path, first.at);
    if let Some(hit) = cx.memo.item_ids.get(&key) {
        return hit;
    }
    let ids = rust_paths_items(&visible.paths, &r.file_path, cx).map(Arc::new);
    cx.memo.item_ids.put(key, ids)
}
