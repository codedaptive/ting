use super::discard_graph_rows::discard_graph_rows;
use super::is_publishing_duplicate::is_publishing_duplicate;
use super::read::read_state;
use super::remove_preparing_files::remove_preparing_files;
use super::Registry;
use crate::StoreError;

impl Registry {
    pub fn drop_publishing_duplicate(&self, graph_id: i64) -> Result<(), StoreError> {
        self.transaction(|rows| {
            let state = read_state(rows)?;
            if !state.graphs.iter().any(|graph| {
                graph.graph_id == graph_id && is_publishing_duplicate(&state, graph)
            }) {
                return Err(StoreError::NotInRegistry {
                    what: format!("publishing duplicate graph {graph_id}"),
                });
            }
            discard_graph_rows(rows, graph_id, None)
        })?;
        remove_preparing_files(&self.state_dir, graph_id)
    }
}
