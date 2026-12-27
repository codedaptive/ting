use persistence_kit::{RowStore, StoragePredicate};

use super::id_eq::id_eq;
use super::layer_matches::layer_matches;
use super::OwnLayerKey;
use crate::StoreError;

pub(super) fn current_generation_match(
    rows: &dyn RowStore,
    key: &OwnLayerKey,
    number: i64,
) -> Result<StoragePredicate, StoreError> {
    let table = "registry_own_layers";
    Ok(StoragePredicate::And(vec![
        layer_matches(rows, table, key)?,
        id_eq(table, "current_generation", number),
    ]))
}
