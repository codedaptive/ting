use super::drop_unpublished_rows::drop_unpublished_rows;
use super::id_eq::id_eq;
use super::remove_preparing_files::remove_preparing_files;
use super::{Registry, StoreState};
use crate::database::query::query_mapped::query_mapped;
use crate::database::query::text_eq::text_eq;
use crate::row::read::{integer, optional_text, text};
use crate::StoreError;

impl Registry {
    pub fn discard_unpublished_graph(&self, graph_id: i64) -> Result<(), StoreError> {
        self.transaction(|rows| {
            let graphs = "registry_graphs";
            let graph = query_mapped(rows, graphs, Some(&id_eq(graphs, "graph_id", graph_id)), &[], None,
                |row| Ok((StoreState::parse(&text(row, "state")?)?, optional_text(row, "identity")?)))?.pop();
            let Some((StoreState::Preparing | StoreState::Publishing, identity)) = graph else {
                return Err(StoreError::NotInRegistry { what: format!("unpublished graph {graph_id}") });
            };
            if let Some(identity) = identity {
                let needs = "registry_job_needs";
                let holders = query_mapped(rows, needs, Some(&text_eq(needs, "identity", &identity)), &[], Some(1),
                    |row| integer(row, "job_id"))?;
                if let Some(&job_id) = holders.first() {
                    return Err(StoreError::HeldByJob { graph_id, job_id });
                }
            }
            remove_preparing_files(&self.state_dir, graph_id)?;
            drop_unpublished_rows(rows, graph_id)
        })
    }
}
