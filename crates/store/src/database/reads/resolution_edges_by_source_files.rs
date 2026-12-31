use super::file_path_chunks::file_path_chunks;
use super::projected_source_nodes::projected_source_nodes;
use super::resolution_edge::ResolutionEdge;
use super::resolution_edges_from_sources::resolution_edges_from_sources;
use crate::database::base::{Store, StoreError};

impl Store {
    pub fn resolution_edges_by_source_files(&self, files: &[String]) -> Result<Vec<ResolutionEdge>, StoreError> {
        if let Some(layer) = self.layer.as_deref() {
            return layer.layered_resolution_edges_by_source_files(files);
        }
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let rows = self.rows();
        let sources = projected_source_nodes(rows.as_ref(), file_path_chunks("nodes", files))?;
        resolution_edges_from_sources(rows.as_ref(), &sources)
    }
}
