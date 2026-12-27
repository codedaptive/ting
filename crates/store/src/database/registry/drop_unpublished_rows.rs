use persistence_kit::RowStore;

use super::id_eq::id_eq;
use super::StoreState;
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::text;
use crate::StoreError;

pub(super) fn drop_unpublished_rows(rows: &dyn RowStore, graph_id: i64) -> Result<(), StoreError> {
    let graphs = "registry_graphs";
    let state = query_mapped(rows, graphs, Some(&id_eq(graphs, "graph_id", graph_id)), &[], None,
        |row| StoreState::parse(&text(row, "state")?))?.pop();
    if !matches!(state, Some(StoreState::Preparing | StoreState::Publishing)) {
        return Err(StoreError::NotInRegistry { what: format!("unpublished graph {graph_id}") });
    }
    for table in ["registry_graph_branches", graphs] {
        rows.delete(table, &id_eq(table, "graph_id", graph_id)).map_err(StoreError::Kit)?;
    }
    Ok(())
}
