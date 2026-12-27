use persistence_kit::{RowStore, StoragePredicate};

use super::id_eq::id_eq;
use super::layer_matches::layer_matches;
use super::LeasedStore;
use crate::database::query::text_eq::text_eq;
use crate::StoreError;

pub(super) fn leased(rows: &dyn RowStore, store: &LeasedStore) -> Result<bool, StoreError> {
    let table = "registry_leases";
    let predicate = match store {
        LeasedStore::Graph(identity) => text_eq(table, "graph_identity", identity),
        LeasedStore::Generation { key, generation } => {
            let Ok(number) = i64::try_from(*generation) else { return Ok(false) };
            StoragePredicate::And(vec![layer_matches(rows, table, key)?, id_eq(table, "generation", number)])
        }
    };
    Ok(rows.count(table, Some(&predicate)).map_err(StoreError::Kit)? > 0)
}
