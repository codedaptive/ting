use crate::Store;
use store_kit::StoreError;
use store_types::BatchReport;
use store_types::IndexCompletion;
use store_types::StoreBatch;

impl Store {
    /// Set the incomplete mark (`INDEX_INCOMPLETE_KEY`) to `updated_at` (milliseconds since the epoch, the caller's
    /// clock), so a job cut short from here on leaves it set (server spec rule 56) and `Store::completion` answers
    /// `IndexCompletion::Incomplete` until `Store::finish_index_job` clears it. Its own commit, like
    /// `Store::set_metadata`: it moves neither `Store::revision` nor the content revision. A reader is
    /// `StoreError::ReadOnly`. On an overlay write handle (`LayeredStore::into_store`) it marks the overlay only
    /// (`LayeredStore::begin_index_job`).
    pub fn begin_index_job(&self, updated_at: i64) -> Result<(), StoreError> {
        if let Some(layer) = self.layer() {
            return layer.begin_index_job(updated_at);
        }
        store_jobs::begin_index_job(self.db(), updated_at)
    }

    /// `Store::finish_index_job_removing` with nothing removed: write `batch` and `metadata` as
    /// `Store::write_batch_with_metadata` does, raise the write count by one and clear the incomplete and copied-in marks
    /// (server spec rules 52, 55 and 56), all in one write transaction: all of it or, on an error, none of it, so a failed finish
    /// leaves the count and the marks as they were. Returns the batch's report and the new count. An empty batch
    /// (`StoreBatch::default()`) with no metadata is the plain finish. A reader is `StoreError::ReadOnly`. It is a
    /// write transaction, so `Store::revision` moves once; the content revision moves only when the batch changes
    /// index content. On an overlay write handle (`LayeredStore::into_store`) the rows, count and marks are the
    /// overlay's (`LayeredStore::finish_index_job`); the base's count never moves.
    pub fn finish_index_job(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        self.finish_index_job_removing(batch, metadata, &[], updated_at)
    }

    /// Write `batch` and `metadata` as `Store::write_batch_with_metadata` does, delete each key of `removed` (a key
    /// with no row is skipped), raise the write count by one and clear the incomplete and copied-in marks (server spec
    /// rules 46, 52, 55 and 56), all in one write transaction: all of it or, on an error, none of it. Returns the batch's report and
    /// the new count. Before anything is written, a reserved key in `removed` is `StoreError::ReservedMetadataKey`
    /// and a key both in `metadata` and in `removed` is `StoreError::MetadataSetAndRemoved`. A reader is
    /// `StoreError::ReadOnly`. On an overlay write handle (`LayeredStore::into_store`) it is
    /// `LayeredStore::finish_index_job_removing`: the overlay's rows, metadata, count and marks; the base never moves.
    pub fn finish_index_job_removing(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        removed: &[&str],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        if let Some(layer) = self.layer() {
            return layer.finish_index_job_removing(batch, metadata, removed, updated_at);
        }
        store_jobs::finish_index_job_removing(self.db(), batch, metadata, removed, updated_at)
    }

    /// The folded read; `Store::own_completion` is the own read. From this store's own metadata, never a merged view
    /// (server spec rule 56): `Incomplete` when the incomplete mark is set, else `Complete` when a write count is
    /// recorded, else `Unrecorded`. An unreadable count is an error (`read_counter`). On an overlay write handle
    /// (`LayeredStore::into_store`) it folds every layer's state, each read from that layer's own metadata, once the
    /// pin is current (`LayeredStore::completion`); `Store::own_completion` is never folded.
    pub fn completion(&self) -> Result<IndexCompletion, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.completion();
        }
        store_jobs::completion(self.db())
    }

    /// The store's own completion, never the stack's: `Incomplete` when its incomplete mark is set, else `Complete`
    /// when a write count is recorded, else `Unrecorded`; a count that is not a decimal `u64` is
    /// `RowError::UnknownValue`. Both keys are read in one statement, so they come from one state of the file (server
    /// spec rule 54). On an overlay write handle (`LayeredStore::into_store`) it is the top layer's own
    /// (`LayeredStore::own_completion`); `Store::completion` folds the stack there. For every layer's own completion
    /// in one state, `Store::read_one_state` answers a `StateRead` whose `LayerState::completion` is read per layer,
    /// with no pin check.
    pub fn own_completion(&self) -> Result<IndexCompletion, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.own_completion();
        }
        store_jobs::own_completion(self.db())
    }

    /// The write count `Store::finish_index_job` raises (server spec rule 52): 0 on an index no job has finished on,
    /// including one made before the count existed. An unreadable count is an error (`read_counter`). On an overlay
    /// write handle (`LayeredStore::into_store`) it answers the overlay's own count while its pin is current
    /// (`LayeredStore::write_count`).
    pub fn write_count(&self) -> Result<u64, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.write_count();
        }
        store_jobs::write_count(self.db())
    }

    /// Whether this store's own copied-in mark (`COPIED_IN_KEY`, server spec rule 55) is set, never the stack's. On an
    /// overlay write handle (`LayeredStore::into_store`) it is the overlay's own mark (`LayeredStore::copied_in`), once
    /// the pin is checked. To read it in one state with the revision, call it inside `Store::read_one_state` (rule
    /// 54).
    pub fn copied_in(&self) -> Result<bool, StoreError> {
        if let Some(layer) = self.layer() {
            return layer.copied_in();
        }
        store_jobs::copied_in(self.db())
    }

    /// Set the copied-in mark (`COPIED_IN_KEY`) to `updated_at` (milliseconds since the epoch, the caller's clock): a
    /// copy-in keeps the sibling's state until its catch-up finishes (server spec rule 55). `Store::finish_index_job`,
    /// `Store::finish_index_job_removing` and `Store::record_caught_up` clear it. Its own commit, like
    /// `Store::set_metadata`: it moves neither `Store::revision` nor the content revision. A reader is
    /// `StoreError::ReadOnly`. On an overlay write handle (`LayeredStore::into_store`) it marks the overlay's own file
    /// only; the base is not touched.
    pub fn mark_copied_in(&self, updated_at: i64) -> Result<(), StoreError> {
        if let Some(layer) = self.layer() {
            return layer.overlay().mark_copied_in(updated_at);
        }
        store_jobs::mark_copied_in(self.db(), updated_at)
    }

    /// The single unmarked write a sync makes when no row changes: it sets each `metadata` key (the revision and the
    /// scope digest) stamped `updated_at`, sets no incomplete mark and leaves the write count as it is (server spec rule
    /// 56), and it ends a copy-in's catch-up (rule 55) by deleting the copied-in mark (`COPIED_IN_KEY`), all in one
    /// write transaction. `Store::revision` moves once; the content revision does not. A reader is
    /// `StoreError::ReadOnly`. On an overlay write handle (`LayeredStore::into_store`) it writes the overlay's own
    /// metadata only; the base is not touched.
    pub fn record_caught_up(&self, metadata: &[(&str, &str)], updated_at: i64) -> Result<(), StoreError> {
        if let Some(layer) = self.layer() {
            return layer.overlay().record_caught_up(metadata, updated_at);
        }
        store_jobs::record_caught_up(self.db(), metadata, updated_at)
    }
}
