use std::collections::{BTreeSet, HashMap};

use super::layered_store::LayeredStore;
use crate::database::base::StoreError;
use crate::database::layered::NodeReads;
use crate::database::reads::resolution_edge::ResolutionEdge;

impl LayeredStore {
    pub(in crate::database) fn layered_resolution_edges_by_source_files(
        &self,
        files: &[String],
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        self.shadowed_reads()?;
        if files.is_empty() {
            return Ok(Vec::new());
        }
        let mut sources = HashMap::new();
        for file in files.iter().collect::<BTreeSet<_>>() {
            for node in self.nodes_by_file(file)? {
                sources.insert(node.id, (node.file_path, node.language));
            }
        }
        self.layered_resolution_edges_from_sources(&sources)
    }
}
