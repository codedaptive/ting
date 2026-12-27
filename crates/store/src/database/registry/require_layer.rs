use persistence_kit::{RowStore, StoragePredicate};

use super::layer_matches::layer_matches;
use super::OwnLayerKey;
use crate::StoreError;

pub(super) fn require_layer(rows: &dyn RowStore, key: &OwnLayerKey) -> Result<StoragePredicate, StoreError> {
    let table = "registry_own_layers";
    let predicate = layer_matches(rows, table, key)?;
    if rows.count(table, Some(&predicate)).map_err(StoreError::Kit)? == 0 {
        return Err(StoreError::NotInRegistry {
            what: format!("own layer {}/{}", key.folder, key.index_folder),
        });
    }
    Ok(predicate)
}
