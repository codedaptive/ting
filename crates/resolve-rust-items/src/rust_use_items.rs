//! `rust_use_items`: the ids of what a file's `use`s of a name name.

use std::sync::Arc;

use crate::rust_paths_items::rust_paths_items;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;

/// The ids of what the `use`s that bind `name` anywhere in `file_path` name, through the project's modules (the fork's
/// `rustUseItems`): `use crate::sync::watch::Receiver` names watch.rs's `Receiver`, never pipe.rs's. Empty when the
/// module holds nothing by that name the index knows (a macro's item); `None` when the file binds no such name, its
/// braces don't pair, or one of its paths cannot be followed.
pub(crate) fn rust_use_items(name: &str, file_path: &str, cx: RustCx) -> Option<Arc<Vec<String>>> {
    let key = format!("use\0{file_path}\0{name}");
    if let Some(hit) = cx.memo.item_ids.get(&key) {
        return hit;
    }
    let uses = rust_uses_of(file_path, cx);
    let ids = uses
        .balanced
        .then(|| uses.paths.get(name))
        .flatten()
        .and_then(|paths| rust_paths_items(paths, file_path, cx))
        .map(Arc::new);
    cx.memo.item_ids.put(key, ids)
}
