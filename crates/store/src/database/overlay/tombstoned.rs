use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::query::text_eq::text_eq;

pub(super) fn tombstoned(overlay: &Store, path: &str) -> Result<bool, StoreError> {
    let predicate = text_eq("path_tombstones", "path", path);
    Ok(overlay.rows().count("path_tombstones", Some(&predicate)).map_err(StoreError::Kit)? > 0)
}
