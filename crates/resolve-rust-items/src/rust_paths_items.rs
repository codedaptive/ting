//! `rust_paths_items`: the ids of what some `use` paths of a file name.

use std::collections::HashSet;

use resolve_rust_modules::rust_module_at;
use crate::rust_use_path_items::rust_use_path_items;
use resolve_scope_data::RustUsePath;
use resolve_rust_context::RustCx;

/// The ids of what the `use` paths `paths` of `file_path` name, each walked from the module it is written in (the
/// fork's `rustPathsItems`); `None` when one cannot be followed. IDs are deduplicated in discovery order, matching
/// JavaScript Set iteration: an alias chooses the first declaration, never the lowest hashed ID.
pub(crate) fn rust_paths_items(
    paths: &[RustUsePath],
    file_path: &str,
    cx: RustCx,
) -> Option<Vec<String>> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    for p in paths {
        let from = rust_module_at(file_path, p.at, cx);
        let items = rust_use_path_items(&p.segs, &from, cx, &mut HashSet::new())?;
        for n in items {
            if seen.insert(n.id.clone()) {
                ids.push(n.id);
            }
        }
    }
    Some(ids)
}
