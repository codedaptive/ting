//! Read the current index state and check its base layers.
use std::collections::HashMap;
use store_handle::Store;
use store_kit::StoreError;

/// The ids of `merged`'s nodes in the paths whose hash differs from `base`'s or that `base` lacks.
pub(super) fn read_layer_ids(merged: &Store, base: &Store) -> Result<Vec<String>, StoreError> {
    let base_hashes: HashMap<String, String> = base.file_hashes()?.into_iter().collect();
    let mut ids = Vec::new();
    for (path, hash) in merged.file_hashes()? {
        if base_hashes.get(&path) == Some(&hash) {
            continue;
        }
        ids.extend(merged.nodes_by_file(&path)?.into_iter().map(|node| node.id));
    }
    Ok(ids)
}
