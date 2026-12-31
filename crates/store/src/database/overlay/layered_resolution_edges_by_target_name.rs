use std::collections::HashMap;

use ::shared::Provenance;

use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::NodeReads;
use crate::database::reads::ranked_resolution_edges::ranked_resolution_edges;
use crate::database::reads::resolution_edge::ResolutionEdge;

impl LayeredStore {
    pub(in crate::database) fn layered_resolution_edges_by_target_name(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        counted_up_to_edge_id: Option<i64>,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        let targets: HashMap<_, _> = self
            .node_targets_by_names(names)?
            .into_iter()
            .map(|(row, id, name)| (id, (name, row)))
            .collect();
        if targets.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<&str> = targets.keys().map(String::as_str).collect();
        let edges: Vec<_> = self
            .edges_into_with_ids(&ids)?
            .into_iter()
            .filter(|(_, edge)| edge.provenance != Some(Provenance::Heuristic))
            .collect();
        ranked_resolution_edges(names, per_name_ceiling, counted_up_to_edge_id, &targets, edges, |kept| {
            let sources: Vec<&str> = kept.iter().map(|(_, edge)| edge.source.as_str()).collect();
            Ok(self
                .nodes_by_ids(&sources)?
                .into_iter()
                .map(|node| (node.id, (node.file_path, node.language)))
                .collect())
        })
    }
}
