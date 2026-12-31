use persistence_kit::RowStore;

use super::id_eq::id_eq;
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::optional_text;
use crate::StoreError;

pub(super) fn graph_identity(rows: &dyn RowStore, graph_id: i64) -> Result<Option<String>, StoreError> {
    let table = "registry_graphs";
    query_mapped(rows, table, Some(&id_eq(table, "graph_id", graph_id)), &[], None,
        |row| optional_text(row, "identity"))?.pop()
        .ok_or_else(|| StoreError::NotInRegistry { what: format!("graph {graph_id}") })
}
