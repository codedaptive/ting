use crate::LayeredStore;
use graph_data::BatchReport;
use graph_data::IndexCompletion;
use graph_data::StoreBatch;
use shared_model::Edge;
use shared_model::Language;
use shared_model::Node;
use shared_model::UnresolvedReference;
use store_handle::LayerOps;
use store_handle::Store;
use store_kit::StoreError;
use store_types::ResolutionEdge;
use graph_data::ResolveBatchReport;

impl LayerOps for LayeredStore {
    fn overlay(&self) -> &Store {
        &self.stack.overlay
    }
    fn close_overlay(self: Box<Self>) -> Result<(), StoreError> {
        self.stack.overlay.close()
    }
    fn begin_index_job(&self, updated_at: i64) -> Result<(), StoreError> {
        self.begin_index_job(updated_at)
    }
    fn completion(&self) -> Result<IndexCompletion, StoreError> {
        self.completion()
    }
    fn copied_in(&self) -> Result<bool, StoreError> {
        self.copied_in()
    }
    fn own_completion(&self) -> Result<IndexCompletion, StoreError> {
        self.own_completion()
    }
    fn finish_index_job_removing(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        removed: &[&str],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        self.finish_index_job_removing(batch, metadata, removed, updated_at)
    }
    fn write_batch_with_metadata(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<BatchReport, StoreError> {
        self.write_batch_with_metadata(batch, metadata, updated_at)
    }
    fn write_count(&self) -> Result<u64, StoreError> {
        self.write_count()
    }
    fn layered_resolution_edges_by_source_language(
        &self,
        language: Language,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        self.layered_resolution_edges_by_source_language(language)
    }
    fn layered_resolution_edges_by_target_name(
        &self,
        names: &[&str],
        per_name_ceiling: usize,
        counted_up_to_edge_id: Option<i64>,
    ) -> Result<Vec<ResolutionEdge>, StoreError> {
        self.layered_resolution_edges_by_target_name(names, per_name_ceiling, counted_up_to_edge_id)
    }
    fn layered_resolution_edges_through(
        &self,
        file_path: &str,
        names: &[&str],
    ) -> Result<Vec<(ResolutionEdge, String)>, StoreError> {
        self.layered_resolution_edges_through(file_path, names)
    }
    fn layered_failed_references_with_full_name(
        &self,
        names: &[&str],
    ) -> Result<Vec<(UnresolvedReference, Node)>, StoreError> {
        self.layered_failed_references_with_full_name(names)
    }
    fn layered_park_references(&self, references: &[UnresolvedReference]) -> Result<usize, StoreError> {
        self.layered_park_references(references)
    }
    fn layered_delete_edges_by_id(&self, edge_ids: &[i64]) -> Result<usize, StoreError> {
        self.layered_delete_edges_by_id(edge_ids)
    }
    fn layered_delete_references_by_row_id(&self, row_ids: &[i64]) -> Result<usize, StoreError> {
        self.layered_delete_references_by_row_id(row_ids)
    }
    fn layered_persist_resolve_batch(
        &self,
        edges: &[Edge],
        resolved_row_ids: &[i64],
        failed: &[UnresolvedReference],
    ) -> Result<ResolveBatchReport, StoreError> {
        self.layered_persist_resolve_batch(edges, resolved_row_ids, failed)
    }
    fn layered_replace_edges_with_references(
        &self,
        edge_ids: &[i64],
        references: &[UnresolvedReference],
    ) -> Result<usize, StoreError> {
        self.layered_replace_edges_with_references(edge_ids, references)
    }
    fn prune_name_segment_vocab(&self) -> Result<(), StoreError> {
        self.prune_name_segment_vocab()
    }
    fn heal_segment_vocab_if_empty(
        &self,
        before_write: Box<dyn FnOnce() -> Result<(), StoreError> + '_>,
    ) -> Result<bool, StoreError> {
        self.heal_segment_vocab_if_empty(before_write)
    }
}
