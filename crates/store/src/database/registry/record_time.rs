use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use super::graph_identity::graph_identity;
use super::id_eq::id_eq;
use super::require_layer::require_layer;
use super::StoreRef;
use crate::StoreError;

pub(super) fn record_time(
    rows: &dyn RowStore, store: &StoreRef, column: &str, value: TypedValue,
) -> Result<(), StoreError> {
    let (table, predicate) = match store {
        StoreRef::Graph(id) => {
            graph_identity(rows, *id)?;
            ("registry_graphs", id_eq("registry_graphs", "graph_id", *id))
        }
        StoreRef::OwnLayer(key) => ("registry_own_layers", require_layer(rows, key)?),
    };
    rows.update(table, BTreeMap::from([(column.into(), value)]), &predicate).map_err(StoreError::Kit)?;
    Ok(())
}
