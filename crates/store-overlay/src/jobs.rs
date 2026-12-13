use crate::LayeredStore;
use store_jobs::record_finished_job;
use store_kit::StoreError;
use store_overrides::write_merged_rows;
use store_graph_adapter::native::LayerStamps;
use store_types::BatchReport;
use store_types::IndexCompletion;
use store_types::StoreBatch;
use store_writes::check_removed_metadata;
use store_writes::delete_metadata;
use store_writes::upsert_metadata;

impl LayeredStore {
    /// Set the overlay's own incomplete mark as `Store::begin_index_job` does; the base is not touched. A read-only
    /// layer is `StoreError::ReadOnly`, and like the other writes it does not check the pin.
    pub fn begin_index_job(&self, updated_at: i64) -> Result<(), StoreError> {
        self.stack.overlay.begin_index_job(updated_at)
    }

    /// `LayeredStore::finish_index_job_removing` with nothing removed: write `batch` and `metadata` as
    /// `LayeredStore::write_batch_with_metadata` does, raise the overlay's write count by one and clear its incomplete
    /// and copied-in marks, in one overlay write transaction: all of it or, on an error, none of it. Returns the batch's report and
    /// the overlay's new count. The layered form of `Store::finish_index_job`; the base is never written, so its count
    /// never moves. A read-only layer is `StoreError::ReadOnly` (`write_shadow`), and like the other writes it does
    /// not check the pin.
    pub fn finish_index_job(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        self.finish_index_job_removing(batch, metadata, &[], updated_at)
    }

    /// Write `batch` and `metadata` as `LayeredStore::write_batch_with_metadata` does, delete each key of `removed`
    /// from the overlay, raise the overlay's write count by one and clear its incomplete and copied-in marks (server spec
    /// rules 55 and 56), in one overlay write
    /// transaction: all of it or, on an error, none of it. Returns the batch's report and the overlay's new count.
    /// Only overlay rows are deleted, never the base's: a removed key's `own_metadata` is then `None` and the merged
    /// read answers from the next layer down that holds it, else the base (server spec rule 11: the sync writes only
    /// to the overlay). The checks of `Store::finish_index_job_removing` come first. A read-only layer is
    /// `StoreError::ReadOnly` (`write_shadow`), and like the other writes it does not check the pin.
    pub fn finish_index_job_removing(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        removed: &[&str],
        updated_at: i64,
    ) -> Result<(BatchReport, u64), StoreError> {
        check_removed_metadata(metadata, removed)?;
        let shadow = self.stack.write_shadow()?;
        store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let report = write_merged_rows(rows, &*self.stack.base, &shadow, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            for key in removed {
                delete_metadata(rows, key)?;
            }
            Ok((report, record_finished_job(rows, updated_at)?))
        })
    }

    /// The overlay store's own write count (`Store::write_count`), never the base's, once the pin is checked
    /// (`LayeredStore::require_current_pin`): a stale or unpinned overlay answers `StoreError::StaleLayer`.
    pub fn write_count(&self) -> Result<u64, StoreError> {
        self.stack.require_current_pin()?;
        self.stack.overlay.write_count()
    }

    /// The top layer's own copied-in mark (`Store::copied_in` on the overlay store), never the base's, once the pin is
    /// checked (`LayeredStore::require_current_pin`): a stale or unpinned overlay answers `StoreError::StaleLayer`.
    pub fn copied_in(&self) -> Result<bool, StoreError> {
        self.stack.require_current_pin()?;
        self.stack.overlay.copied_in()
    }

    /// The top layer's own completion (`Store::own_completion` on the overlay store), never folded with the base's
    /// (unlike `LayeredStore::completion`), once the pin is checked (`LayeredStore::require_current_pin`): a stale or
    /// unpinned overlay answers `StoreError::StaleLayer`.
    pub fn own_completion(&self) -> Result<IndexCompletion, StoreError> {
        self.stack.require_current_pin()?;
        self.stack.overlay.own_completion()
    }

    /// The folded answer: every layer's own completion folded (`stack_completion`), once the pin is checked
    /// (`LayeredStore::require_current_pin`): a stale or unpinned overlay answers `StoreError::StaleLayer`.
    /// `LayeredStore::own_completion` is the top layer's own.
    pub fn completion(&self) -> Result<IndexCompletion, StoreError> {
        self.stack.require_current_pin()?;
        Ok(stack_completion(self.layer_stamps()?.into_iter().map(|(_, state, _)| state.completion)))
    }
}

/// A stack's completion from its layers' (server spec rules 52 and 56): `Incomplete` when any layer is `Incomplete`,
/// else `Unrecorded` when any layer is `Unrecorded`, else `Complete`. No layers answers `Unrecorded`: nothing records
/// a finished job. Layer order does not matter.
fn stack_completion(layers: impl IntoIterator<Item = IndexCompletion>) -> IndexCompletion {
    let mut any_layer = false;
    let mut any_unrecorded = false;
    for layer in layers {
        any_layer = true;
        match layer {
            IndexCompletion::Incomplete => return IndexCompletion::Incomplete,
            IndexCompletion::Unrecorded => any_unrecorded = true,
            IndexCompletion::Complete => {}
        }
    }
    if any_layer && !any_unrecorded {
        IndexCompletion::Complete
    } else {
        IndexCompletion::Unrecorded
    }
}
