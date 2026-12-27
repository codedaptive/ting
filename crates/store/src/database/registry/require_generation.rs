use persistence_kit::{RowStore, StoragePredicate};

use super::id_eq::id_eq;
use super::layer_matches::layer_matches;
use super::OwnLayerKey;
use crate::StoreError;

pub(super) fn require_generation(
    rows: &dyn RowStore, key: &OwnLayerKey, generation: u64,
) -> Result<(i64, StoragePredicate), StoreError> {
    let missing = || StoreError::NotInRegistry {
        what: format!("generation {}/{}#{generation}", key.folder, key.index_folder),
    };
    let number = i64::try_from(generation).map_err(|_| missing())?;
    let table = "registry_own_generations";
    let predicate = StoragePredicate::And(vec![
        layer_matches(rows, table, key)?, id_eq(table, "generation", number),
    ]);
    if rows.count(table, Some(&predicate)).map_err(StoreError::Kit)? == 0 {
        return Err(missing());
    }
    Ok((number, predicate))
}
