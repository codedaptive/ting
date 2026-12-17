use crate::Store;
use graph_api::ReferenceWrites;
use graph_data::EdgeKey;
use shared_model::Edge;
use shared_model::Language;
use shared_model::UnresolvedReference;
use store_kit::StoreError;
use store_types::ResolutionEdge;
use graph_data::ResolveBatchReport;

impl Store {
    /// Edges from stored source nodes of `language`, except `contains` and heuristic edges (the fork's
    /// `getResolutionEdgesBySourceLanguage`). Null provenance is kept. The target need not exist. Each result
    /// carries its stored id and source file/language; result order is unspecified, as in the fork's query.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view with layered edge
    /// ids, the ids the handle's row-id writes (`replace_edges_with_references`, `delete_edges_by_id`) take
    /// (`LayeredStore::layered_resolution_edges_by_source_language`).
    pub fn resolution_edges_by_source_language(&self, language: Language) -> Result<Vec<ResolutionEdge>, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_resolution_edges_by_source_language(language);
        }
        store_resolve::resolution_edges_by_source_language(self.db(), language)
    }

    /// The edges whose target node is named one of `names` (exactly, as `nodes_by_name`), leaving out edges a
    /// synthesizer made (`provenance` `heuristic`): the fork's `getResolutionEdgesByTargetName`, which a sync reads
    /// after `names` gained or lost a definition. A name whose edges number more than `per_name_ceiling` is left out
    /// whole (the fork's default is 500); with `counted_up_to_edge_id`, only edges up to that id count toward it,
    /// and later ones are still returned under a name that stays below it, but a name none of whose edges count is
    /// left out, as the fork's `GROUP BY` gives it no row. An edge whose source node is not stored counts but is not
    /// returned, as the fork's join drops it. A repeated name is read once.
    ///
    /// Order: by name as `kept_target_names` orders them (byte-wise up to 500 names; past that, the fork's
    /// 500-name chunks), then target node in row order, then edge kind (byte-wise), then edge id. The fork's query
    /// has no `ORDER BY`; this is the order its plan walks (the sorted `IN` list, `idx_nodes_name` on `name`, then
    /// `idx_edges_target_kind`), made explicit. No names read nothing.
    /// The count, kept names and order are `ranked_resolution_edges`.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view with layered edge
    /// ids, the ids the handle's row-id writes (`replace_edges_with_references`, `delete_edges_by_id`) take
    /// (`LayeredStore::layered_resolution_edges_by_target_name`); there a target's place is its layered node row id
    /// (`LayeredRowIds::node_row_ids`), the id the merged node catalog gives it.
    pub fn resolution_edges_by_target_name(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        counted_up_to_edge_id: Option<i64>,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_resolution_edges_by_target_name(names, per_name_ceiling, counted_up_to_edge_id);
        }
        store_resolve::resolution_edges_by_target_name(self.db(), names, per_name_ceiling, counted_up_to_edge_id)
    }

    /// Edges from stored nodes in `file_path` whose extracted `refName` is in `names`, or has a nonempty prefix
    /// before its first dot in `names` (the fork's `THROUGH_NAMES`). Both endpoints must exist. `contains` and
    /// heuristic edges are excluded; NULL provenance is kept. Order is unspecified, as in the fork's query.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the stack's merged view with layered edge
    /// ids, the ids the handle's row-id writes take (`LayeredStore::layered_resolution_edges_through`).
    pub fn resolution_edges_through(
        &self,
        file_path: &str,
        names: &[&str],
    ) -> Result<Vec<(ResolutionEdge, String)>, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_resolution_edges_through(file_path, names);
        }
        store_resolve::resolution_edges_through(self.db(), file_path, names)
    }

    /// In one transaction, in this order: write `edges` (as `write_batch` with edges only), delete the
    /// `unresolved_refs` rows whose row id is in `resolved_row_ids` (as `delete_references_by_row_id`), and mark
    /// `failed` failed by row id (as `park_references`). These are the three calls resolve makes per batch, fused:
    /// the revision moves once instead of three times, and a failure in any step rolls back all three.
    /// On an overlay write handle (`LayeredStore::into_store`) the ids are the layered ids the handle's reads hand
    /// out, and it does the same to the merged view in one overlay transaction, writing neither the base nor a base
    /// row id into the overlay (`LayeredStore::layered_persist_resolve_batch`).
    pub fn persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_persist_resolve_batch(edges, resolved_row_ids, failed);
        }
        store_writes::persist_resolve_batch(self.db(), edges, resolved_row_ids, failed)
    }

    /// Delete the edges whose row id is in `edge_ids` (as `delete_edges_by_id`), then store `references` as pending
    /// (as `write_batch` stores references; their `row_id` is ignored), in one transaction: the fork's
    /// `replaceResolutionEdgesWithUnresolvedRefs`, which `resurrectStaleResolutionEdges` calls with the edges
    /// `resolution_edges_by_target_name` read. If a reference cannot be stored, no edge is deleted. Returns the
    /// edges removed.
    /// On an overlay write handle (`LayeredStore::into_store`) the ids are the layered ids the handle's reads hand
    /// out, and it does the same to the merged view, by the edges' keys, writing the overlay only
    /// (`LayeredStore::layered_replace_edges_with_references`).
    pub fn replace_edges_with_references(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.layered_replace_edges_with_references(edge_ids, references);
        }
        store_writes::replace_edges_with_references(self.db(), edge_ids, references)
    }

    /// Delete the edges `edge_keys` name (as `delete_edges_by_key`), then store `references` as pending (as
    /// `write_batch` stores references; their `row_id` is ignored), in one transaction; the key-named twin of
    /// `replace_edges_with_references`. If a reference cannot be stored, no edge is deleted. Returns the edges
    /// removed.
    /// On an overlay write handle (`LayeredStore::into_store`) it writes the overlay only, never the base
    /// (`ReferenceWrites for LayeredStore`).
    pub fn replace_edges_by_key_with_references(
        &self,
        edge_keys: &[EdgeKey],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError> {
        if let Some(layer) = self.layer() {
            return Ok(ReferenceWrites::replace_edges_by_key_with_references(layer, edge_keys, references)?);
        }
        store_writes::replace_edges_by_key_with_references(self.db(), edge_keys, references)
    }
}
