//! `rust_glob_items`: the ids of the items of a name a file's globs bring in.

use std::collections::HashSet;
use std::sync::Arc;

use crate::rust_globbed_items::rust_globbed_items;
use resolve_rust_modules::rust_module_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;

/// The ids of the items named `name` that the globs of `file_path` bring in (the fork's `rustGlobItems`): `use
/// dioxus::prelude::*` brings in what that module re-exports from the crates it is built from. `None` when the file
/// has no globs or they cannot be followed (the module names they end in then say what they bring instead).
pub(crate) fn rust_glob_items(name: &str, file_path: &str, cx: RustCx) -> Option<Arc<Vec<String>>> {
    let key = format!("glob\0{file_path}\0{name}");
    if let Some(hit) = cx.memo.item_ids.get(&key) {
        return hit;
    }
    let uses = rust_uses_of(file_path, cx);
    let items = if uses.balanced && !uses.glob_paths.is_empty() {
        let from_of =
            |g: &resolve_scope_data::RustUsePath| rust_module_at(file_path, g.at, cx);
        rust_globbed_items(&uses.glob_paths, &from_of, name, cx, &mut HashSet::new())
    } else {
        None
    };
    let ids = items.map(|items| {
        let mut seen = HashSet::new();
        Arc::new(
            items
                .into_iter()
                .map(|n| n.id)
                .filter(|id| seen.insert(id.clone()))
                .collect(),
        )
    });
    cx.memo.item_ids.put(key, ids)
}
