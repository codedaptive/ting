use super::is_publishing_duplicate::is_publishing_duplicate;
use super::remove_preparing_files::remove_preparing_files;
use super::Registry;
use crate::StoreError;

impl Registry {
    pub fn drop_publishing_duplicate(&self, graph_id: i64) -> Result<(), StoreError> {
        let state = self.read()?;
        if !state.graphs.iter().any(|graph| {
            graph.graph_id == graph_id && is_publishing_duplicate(&state, graph)
        }) {
            return Err(StoreError::NotInRegistry { what: format!("publishing duplicate graph {graph_id}") });
        }
        remove_preparing_files(&self.state_dir, graph_id)?;
        self.drop_unpublished_graph(graph_id)
    }
}
