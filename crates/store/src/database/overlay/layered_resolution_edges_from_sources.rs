use std::collections::HashMap;

use ::shared::{EdgeKind, Language, Provenance};

use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use crate::database::base::StoreError;
use crate::database::reads::resolution_edge::ResolutionEdge;

impl LayeredStore {
    pub(super) fn layered_resolution_edges_from_sources(
        &self,
        sources: &HashMap<String, (String, Language)>,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        let ids: Vec<&str> = sources.keys().map(String::as_str).collect();
        Ok(self
            .edges_out_of_with_ids(&ids)?
            .into_iter()
            .filter(|(_, edge)| edge.kind != EdgeKind::Contains && edge.provenance != Some(Provenance::Heuristic))
            .filter_map(|(edge_id, edge)| {
                let (path, language) = sources.get(&edge.source)?;
                Some(ResolutionEdge {
                    edge_id,
                    source_file_path: path.clone(),
                    source_language: *language,
                    edge,
                })
            })
            .collect())
    }
}
