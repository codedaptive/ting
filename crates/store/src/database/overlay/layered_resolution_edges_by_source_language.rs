//! `LayeredStore::layered_resolution_edges_by_source_language`: resolution edges leaving a language's nodes over a
//! stack.

use std::collections::HashMap;

use ::shared::{EdgeKind, Language, Provenance};

use super::layered_row_ids::LayeredRowIds;
use super::layered_store::LayeredStore;
use crate::database::base::store_error::StoreError;
use crate::database::layered::CatalogReads;
use crate::database::reads::resolution_edge::ResolutionEdge;

/// How many catalog rows one page of the merged node catalog reads while collecting the language's nodes.
const CATALOG_PAGE: usize = 1000;

impl LayeredStore {
    /// `Store::resolution_edges_by_source_language` over the merged view: the source nodes are the merged node
    /// catalog's nodes of `language` (`node_catalog_after`, paged over the stack), each with its file, and their
    /// edges are the merged view's (`edges_out_of_with_ids`), less `contains` and heuristic edges (NULL provenance
    /// kept). Each edge carries its layered id: a base edge keeps its id and this layer's own edge is
    /// `encode(depth, local)`, the ids the handle's row-id writes take. Runs the pin check (`shadowed_reads`). Result
    /// order is unspecified, as the `Store` form's.
    pub(in crate::database) fn layered_resolution_edges_by_source_language(
        &self,
        language: Language,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        self.shadowed_reads()?;
        let mut sources: HashMap<String, String> = HashMap::new();
        let mut after = 0;
        loop {
            let page = self.node_catalog_after(after, CATALOG_PAGE)?;
            let Some(last) = page.last() else { break };
            after = last.row_id;
            let full = page.len() == CATALOG_PAGE;
            sources.extend(page.into_iter().filter(|row| row.language == language).map(|row| (row.id, row.file_path)));
            if !full {
                break;
            }
        }
        let ids: Vec<&str> = sources.keys().map(String::as_str).collect();
        Ok(self
            .edges_out_of_with_ids(&ids)?
            .into_iter()
            .filter(|(_, edge)| edge.kind != EdgeKind::Contains && edge.provenance != Some(Provenance::Heuristic))
            .filter_map(|(edge_id, edge)| {
                Some(ResolutionEdge {
                    edge_id,
                    source_file_path: sources.get(&edge.source)?.clone(),
                    source_language: language,
                    edge,
                })
            })
            .collect())
    }
}
