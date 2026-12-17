//! `indexed_dirty_paths`: the uncommitted paths the index holds, when the stored set can be trusted.

use crate::indexed_dirty_paths_key::INDEXED_DIRTY_PATHS_KEY;
use graph_data::GraphError;

/// The paths stored under `INDEXED_DIRTY_PATHS_KEY` when the set was written for `stamp` (the fork's
/// `indexedDirtyPaths`); `None` when nothing is stored, when it is not the `{"commit", "paths"}` object, when its
/// commit is another, or when a path is empty, absolute or climbs with `..`: a set that fails any check is not
/// trusted, and the caller treats the index as having no known dirty paths.
pub fn indexed_dirty_paths(store: &dyn graph_api::SyncReads, stamp: &str) -> Result<Option<Vec<String>>, GraphError> {
    let Some(text) = store.metadata(INDEXED_DIRTY_PATHS_KEY)? else {
        return Ok(None);
    };
    let Ok(state) = serde_json::from_str::<serde_json::Value>(&text) else {
        return Ok(None);
    };
    if state.get("commit").and_then(|c| c.as_str()) != Some(stamp) {
        return Ok(None);
    }
    let Some(list) = state.get("paths").and_then(|p| p.as_array()) else {
        return Ok(None);
    };
    let mut paths = Vec::with_capacity(list.len());
    for path in list {
        match path.as_str() {
            Some(p) if is_safe_relative(p) => paths.push(p.to_string()),
            _ => return Ok(None),
        }
    }
    Ok(Some(paths))
}

/// Non-empty, not absolute, and no `..` segment.
fn is_safe_relative(path: &str) -> bool {
    !path.is_empty() && !std::path::Path::new(path).is_absolute() && !path.split('/').any(|s| s == "..")
}
