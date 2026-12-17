use crate::LayeredStore;
use graph_api::LayeredRowIds;
use graph_api::NodeReads;
use graph_api::SyncReads;
use graph_data::GraphError;
use shared_model::EdgeKind;
use shared_model::Provenance;
use shared_model::UnresolvedReference;
use std::collections::HashMap;
use std::collections::HashSet;
use store_kit::StoreError;
use store_reads::json_ref_name;
use store_resolve::through_names;
use store_types::ResolutionEdge;

/// Each read runs the pin check first (`shadowed_reads` or `require_current_pin`). `metadata` answers the overlay's
/// value for the key when it has one, else the base's. The two synthesis checks answer true when the overlay does,
/// or when the base does at a path whose base content the overlay leaves visible (`ShadowedReads::hides_content`):
/// a base row at a path the overlay content-shadows no longer counts, but a base synthesized edge or synthesis input
/// that an overlay synthesis replace hid or left out still does (the overlay's `synthesis_inputs` cannot name a base
/// file), so the checks err toward synthesis being due.
impl SyncReads for LayeredStore {
    fn metadata(&self, key: &str) -> Result<Option<String>, GraphError> {
        self.stack.require_current_pin()?;
        match self.stack.overlay.metadata(key)? {
            Some(value) => Ok(Some(value)),
            None => self.stack.base.metadata(key),
        }
    }

    fn distinct_node_names(&self) -> Result<Vec<String>, GraphError> {
        Ok(store_merge::layered_distinct_node_names(&self.stack)?)
    }

    fn pending_references_in_files_after(
        &self,
        files: &[String],
        after: i64,
        limit: usize,
        prerequisites: Option<bool>,
    ) -> Result<Vec<UnresolvedReference>, GraphError> {
        Ok(self.layered_pending_references_in_files_after(files, after, limit, prerequisites)?)
    }

    fn has_synthesized_edges_touching_file(&self, path: &str) -> Result<bool, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        Ok(self.stack.overlay.has_synthesized_edges_touching_file(path)?
            || (!shadow.hides_content(path) && self.stack.base.has_synthesized_edges_touching_file(path)?))
    }

    fn was_synthesis_input(&self, path: &str) -> Result<bool, GraphError> {
        let shadow = self.stack.shadowed_reads()?;
        Ok(self.stack.overlay.was_synthesis_input(path)?
            || (!shadow.hides_content(path) && self.stack.base.was_synthesis_input(path)?))
    }
}

impl LayeredStore {
    /// `Store::resolution_edges_through` over the merged view: the source nodes are the merged `nodes_by_file` answer
    /// for `file_path`, and their edges the merged view's (`edges_out_of_with_ids`), less `contains` and heuristic
    /// edges (NULL provenance kept), whose `refName` passes `through_names`. The `refName` is read from the edge's
    /// metadata written back as JSON text, which is the text a store writes for it (`edge_to_columns`). Both
    /// endpoints must be in the merged view; each target's file is the merged view's. Each edge carries its layered
    /// id: a base edge keeps its id and this layer's own edge is `encode(depth, local)`, the ids the handle's row-id
    /// writes take. Runs the pin check (`shadowed_reads`). Order is unspecified, as the `Store` form's.
    pub(crate) fn layered_resolution_edges_through(
        &self,
        file_path: &str,
        names: &[&str],
    ) -> Result<Vec<(ResolutionEdge, String)>, StoreError> {
        self.stack.shadowed_reads()?;
        let wanted: HashSet<&str> = names.iter().copied().collect();
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let sources: HashMap<String, _> =
            self.nodes_by_file(file_path)?.into_iter().map(|node| (node.id, (node.file_path, node.language))).collect();
        let ids: Vec<&str> = sources.keys().map(String::as_str).collect();
        let edges: Vec<_> = self
            .edges_out_of_with_ids(&ids)?
            .into_iter()
            .filter(|(_, edge)| edge.kind != EdgeKind::Contains && edge.provenance != Some(Provenance::Heuristic))
            .filter(|(_, edge)| {
                let metadata = edge.metadata.as_ref().and_then(|map| serde_json::to_string(map).ok());
                metadata.and_then(|text| json_ref_name(&text)).is_some_and(|name| through_names(&name, &wanted))
            })
            .collect();
        let target_ids: Vec<&str> = edges.iter().map(|(_, edge)| edge.target.as_str()).collect();
        let targets: HashMap<String, String> =
            self.nodes_by_ids(&target_ids)?.into_iter().map(|node| (node.id, node.file_path)).collect();
        Ok(edges
            .into_iter()
            .filter_map(|(edge_id, edge)| {
                let (source_file_path, source_language) = sources.get(&edge.source)?.clone();
                let target_file_path = targets.get(&edge.target)?.clone();
                Some((ResolutionEdge { edge_id, edge, source_file_path, source_language }, target_file_path))
            })
            .collect())
    }
}
