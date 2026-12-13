use crate::LayeredStore;
use shared::EdgeKind;
use shared::Language;
use shared::Provenance;
use std::collections::HashMap;
use std::collections::HashSet;
use store_kit::StoreError;
use store_resolve::ranked_resolution_edges;
use graph_api::backend::LayeredRowIds;
use store_graph_adapter::native::{CatalogReads, NodeReads};
use store_types::ResolutionEdge;

/// How many catalog rows one page of the merged node catalog reads while collecting the language's nodes.
const CATALOG_PAGE: usize = 1000;

impl LayeredStore {
    /// `Store::resolution_edges_by_source_language` over the merged view: the source nodes are the merged node
    /// catalog's nodes of `language` (`node_catalog_after`, paged over the stack), each with its file, and their
    /// edges are the merged view's (`edges_out_of_with_ids`), less `contains` and heuristic edges (NULL provenance
    /// kept). Each edge carries its layered id: a base edge keeps its id and this layer's own edge is
    /// `encode(depth, local)`, the ids the handle's row-id writes take. Runs the pin check (`shadowed_reads`). Result
    /// order is unspecified, as the `Store` form's.
    pub(crate) fn layered_resolution_edges_by_source_language(
        &self,
        language: Language,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        self.stack.shadowed_reads()?;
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

impl LayeredStore {
    /// `Store::resolution_edges_by_target_name` over the merged view. The targets are the merged `nodes_by_name`
    /// answer for each distinct name, and their edges the merged view's (`edges_into_with_ids`), less heuristic edges
    /// (NULL provenance kept), each with its layered id: a base edge keeps its id and this layer's own edge is
    /// `encode(depth, local)`, the ids the handle's row-id writes take. `counted_up_to_edge_id` is compared with those
    /// ids; the handle's watermark (`max_edge_id`) is in the same space. The count, kept names and order are
    /// `ranked_resolution_edges`, with each source's file and language from the merged `nodes_by_ids`: an edge whose
    /// source node the merged view lacks counts but is not returned. A target's place in the order is its node row,
    /// as the `Store` form's: its layered node row id (`LayeredRowIds::node_row_ids`), the id the merged node catalog
    /// gives it, so targets fall in the order one index synced with the same changes numbers its node rows. Runs the
    /// pin check (`shadowed_reads`).
    pub(crate) fn layered_resolution_edges_by_target_name(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        counted_up_to_edge_id: Option<i64>,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        self.stack.shadowed_reads()?;
        let mut named: HashMap<String, String> = HashMap::new();
        let mut seen = HashSet::new();
        for name in names.iter().copied().filter(|name| seen.insert(*name)) {
            named.extend(self.nodes_by_name(name)?.into_iter().map(|node| (node.id, name.to_owned())));
        }
        let named_ids: Vec<&str> = named.keys().map(String::as_str).collect();
        // Target id -> (name, layered node row id).
        let targets: HashMap<String, (String, i64)> = self
            .node_row_ids(&named_ids)?
            .into_iter()
            .filter_map(|(row_id, id)| {
                let name = named.get(&id)?.clone();
                Some((id, (name, row_id)))
            })
            .collect();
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
