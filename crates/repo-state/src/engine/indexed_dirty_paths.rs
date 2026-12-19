use super::INDEXED_DIRTY_PATHS_KEY;
use ::store::Store;
use ::store::StoreError;

pub fn indexed_dirty_paths(store: &Store, stamp: &str) -> Result<Option<Vec<String>>, StoreError> {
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

fn is_safe_relative(path: &str) -> bool {
    !path.is_empty() && !std::path::Path::new(path).is_absolute() && !path.split('/').any(|s| s == "..")
}
