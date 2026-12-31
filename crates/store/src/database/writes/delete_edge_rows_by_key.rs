use persistence_kit::RowStore;

use crate::database::base::store_error::StoreError;
use crate::database::keys::EdgeKey;
use crate::database::query::edge_key_matches::edge_key_matches;

pub(in crate::database) fn delete_edge_rows_by_key(
    rows: &dyn RowStore,
    keys: &[EdgeKey],
) -> Result<usize, StoreError> {
    let mut removed = 0;
    for key in keys {
        removed += rows
            .delete("edges", &edge_key_matches(key))
            .map_err(StoreError::Kit)?;
    }
    Ok(removed)
}
