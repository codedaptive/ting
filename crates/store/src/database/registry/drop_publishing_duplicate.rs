use super::is_publishing_duplicate::is_publishing_duplicate;
use super::remove_store_files::remove_store_files;
use super::Registry;
use crate::location::{preparing_graph_file_path, search_index_file_path};
use crate::StoreError;

impl Registry {
    pub fn drop_publishing_duplicate(&self, graph_id: i64) -> Result<(), StoreError> {
        let state = self.read()?;
        if !state.graphs.iter().any(|graph| {
            graph.graph_id == graph_id && is_publishing_duplicate(&state, graph)
        }) {
            return Err(StoreError::NotInRegistry { what: format!("publishing duplicate graph {graph_id}") });
        }
        let file = preparing_graph_file_path(&self.state_dir, graph_id);
        remove_store_files(&file, &search_index_file_path(&file))?;
        self.drop_unpublished_graph(graph_id)
    }
}
