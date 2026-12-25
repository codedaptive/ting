use super::id_eq::id_eq;
use super::{Registry, StoreState};
use crate::database::query::query_mapped::query_mapped;
use crate::row::read::text;
use crate::StoreError;

impl Registry {
    pub fn drop_unpublished_graph(&self, graph_id: i64) -> Result<(), StoreError> {
        self.transaction(|rows| {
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
        })
    }
}
