use crate::LayeredStore;
use shared::Edge;
use shared::UnresolvedReference;
use store_kit::StoreError;
use store_overrides::layered_edge_keys;
use store_overrides::overlay_reference_ids;
use store_overrides::overlay_references;
use store_overrides::write_merged_rows;
use store_parking::park_reference_rows;
use store_graph_adapter::native::ReferenceWrites;
use store_types::ResolveBatchReport;
use store_types::StoreBatch;
use store_writes::delete_reference_rows;

impl LayeredStore {
    /// What `Store::delete_references_by_row_id` does on one index, done to the merged view, in one overlay
    /// transaction: each layered id is mapped to an overlay row (`overlay_reference_ids`, which copies a base row's
    /// key group in first, so its identical siblings stay), then those rows are deleted (`delete_reference_rows`).
    /// Returns the rows removed: an id naming no row the merged view shows removes nothing, and a repeated id counts
    /// once. The base is never written.
    pub(crate) fn layered_delete_references_by_row_id(&self, row_ids: &[i64]) -> Result<usize, StoreError> {
        let shadow = self.stack.write_shadow()?;
        store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let locals = overlay_reference_ids(&self.stack, rows, &shadow, row_ids)?;
            let ids: Vec<i64> = row_ids.iter().filter_map(|id| locals.get(id).copied()).collect();
            delete_reference_rows(rows, &ids)
        })
    }

    /// What `Store::park_references` does on one index, done to the merged view, in one overlay transaction: each
    /// reference's layered `row_id` is mapped to an overlay row (`overlay_reference_ids`, which copies a base row's
    /// key group in first, so its identical siblings keep their own status), then the overlay rows are parked
    /// (`park_reference_rows`). A reference without a row id, or with one naming no row the merged view shows, is
    /// skipped. Returns the rows changed, counted as one index counts them. The base is never written.
    pub(crate) fn layered_park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
        let shadow = self.stack.write_shadow()?;
        store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let ids: Vec<i64> = references.iter().filter_map(|reference| reference.row_id).collect();
            let locals = overlay_reference_ids(&self.stack, rows, &shadow, &ids)?;
            park_reference_rows(rows, &overlay_references(references, &locals))
        })
    }

    /// What `Store::persist_resolve_batch` does on one index, done to the merged view, in one overlay transaction:
    /// the layered ids of `resolved_row_ids` and `failed` are mapped to overlay rows (`overlay_reference_ids`, which
    /// copies a base row's key group in first), then `edges` are written (`write_merged_rows`: an edge a visible base
    /// edge already has counts as a duplicate, as one index keeps the edge it holds), the resolved rows deleted and
    /// the failed ones parked by their overlay row ids. An id naming no row the merged view shows is skipped, as one
    /// index skips an unknown id, so the report's counts are one index's. The base is never written; a failure in
    /// any step leaves the overlay as it was.
    pub(crate) fn layered_persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport, StoreError> {
        let shadow = self.stack.write_shadow()?;
        store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let ids: Vec<i64> = resolved_row_ids
                .iter()
                .copied()
                .chain(failed.iter().filter_map(|reference| reference.row_id))
                .collect();
            let locals = overlay_reference_ids(&self.stack, rows, &shadow, &ids)?;
            let written =
                write_merged_rows(rows, &*self.stack.base, &shadow, &StoreBatch { edges, ..StoreBatch::default() })?;
            let resolved: Vec<i64> = resolved_row_ids.iter().filter_map(|id| locals.get(id).copied()).collect();
            let deleted = delete_reference_rows(rows, &resolved)?;
            let parked = park_reference_rows(rows, &overlay_references(failed, &locals))?;
            Ok(ResolveBatchReport { written, deleted, parked })
        })
    }

    /// What `Store::replace_edges_with_references` does on one index, done to the merged view: each layered id
    /// becomes the key of the edge it names (`layered_edge_keys`; an unknown or hidden id drops out), then
    /// `ReferenceWrites::replace_edges_by_key_with_references` deletes those edges and stores `references` pending in
    /// the overlay, in one overlay transaction: if a reference cannot be stored, no edge goes. Returns the edges
    /// removed. The base is never written.
    pub(crate) fn layered_replace_edges_with_references(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError> {
        let keys = layered_edge_keys(&self.stack, &*self.stack.write_shadow()?, edge_ids)?;
        ReferenceWrites::replace_edges_by_key_with_references(self, &keys, references)
    }
}
