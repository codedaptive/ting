use super::is_publishing_duplicate::is_publishing_duplicate;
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
        self.discard_unpublished_graph(graph_id, None)
    }
}
