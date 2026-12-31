use super::graph_identity::graph_identity;
use super::put_branch::put_branch;
use super::Registry;
use crate::StoreError;

impl Registry {
    pub fn add_graph_branch(&self, graph_id: i64, branch: &str) -> Result<(), StoreError> {
        self.transaction(|rows| {
            graph_identity(rows, graph_id)?;
            put_branch(rows, graph_id, branch)
        })
    }
}
