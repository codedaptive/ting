use std::collections::BTreeSet;

use persistence_kit::TypedValue;

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;

pub(in crate::database) fn shadowed_paths(overlay: &Store) -> Result<BTreeSet<String>, StoreError> {
    let tombstones = overlay
        .rows()
        .query_projected("path_tombstones", &["path"], None, &[], None, None)
        .map_err(StoreError::Kit)?;
    let mut paths: BTreeSet<String> = tombstones
        .into_iter()
        .filter_map(|row| match row.get("path") {
            Some(TypedValue::Text(path)) => Some(path.clone()),
            _ => None,
        })
        .collect();
    paths.extend(overlay.file_paths()?);
    Ok(paths)
}
