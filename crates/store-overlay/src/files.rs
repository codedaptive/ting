use crate::LayeredStore;
use graph_api::FileWrites;
use graph_data::BatchReport;
use graph_data::GraphError;
use graph_data::ReplaceReport;
use graph_data::StoreBatch;
use persistence_kit::StoragePredicate;
use std::sync::Arc;
use store_kit::StoreError;
use store_overrides::content_paths;
use store_overrides::drop_merged_file;
use store_overrides::shadow_with_paths;
use store_overrides::write_merged_rows;
use store_revisions::now_millis;
use store_schema::BASE_CONTENT_REVISION_KEY;
use store_schema::OVERLAY_TABLES;
use store_writes::check_removed_metadata;
use store_writes::delete_metadata;
use store_writes::upsert_metadata;

/// Each write is one overlay transaction and answers what a single index answers after the same writes: rows go
/// into the overlay, a deleted base path is tombstoned, and the base is never written. Writes do not check the pin
/// (`write_shadow`).
impl FileWrites for LayeredStore {
    /// The batch's rows into the overlay (`write_merged_rows`).
    fn write_batch(&self, batch: &StoreBatch) -> Result<BatchReport, GraphError> {
        let shadow = self.stack.write_shadow()?;
        Ok(store_handle::database(&self.stack.overlay)
            .write_transaction(|rows| write_merged_rows(rows, &*self.stack.base, &shadow, batch))?)
    }

    /// Each path dropped from the merged view in the order given (`drop_merged_file`), then the batch written;
    /// `deleted_nodes` counts the merged nodes the paths had. A path the batch holds a content `files` row for
    /// (`content_paths`) is not tombstoned: that row content-shadows it. Any other dropped path the base has rows at,
    /// or that is already shadowed, is tombstoned, so a same-hash `files` row the batch writes there is never a stat
    /// record (`stat_paths`): the base's nodes, edges and references at the path stay hidden, as a single index has
    /// none there after the same replace. A path given twice deletes nothing the second time, as in a single index.
    fn replace_file_rows(&self, paths: &[&str], batch: &StoreBatch) -> Result<ReplaceReport, GraphError> {
        let mut shadow = self.stack.write_shadow()?;
        Ok(store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let (content, _) = content_paths(&*self.stack.base, batch)?;
            let mut deleted_nodes = 0;
            for path in paths {
                let held = content.contains(path);
                deleted_nodes += drop_merged_file(rows, &*self.stack.base, &shadow, path, held)?;
                shadow = Arc::new(shadow_with_paths(&*self.stack.base, &shadow, &[path], &[])?);
            }
            let written = write_merged_rows(rows, &*self.stack.base, &shadow, batch)?;
            Ok(ReplaceReport { deleted_nodes, written })
        })?)
    }

    /// The path dropped from the merged view (`drop_merged_file`, tombstoned); the merged nodes it had.
    fn delete_file_rows(&self, path: &str) -> Result<usize, GraphError> {
        let shadow = self.stack.write_shadow()?;
        Ok(store_handle::database(&self.stack.overlay)
            .write_transaction(|rows| drop_merged_file(rows, &*self.stack.base, &shadow, path, false))?)
    }
}

impl LayeredStore {
    /// Delete every row of the overlay's nodes, edges, references, files, BM25 counts, synthesis inputs, path
    /// tombstones, edge and reference overrides and segment vocabulary, its pin, and its metadata row for each key
    /// of `removed`, in one overlay write transaction: all of it or none. A reserved key in `removed` is
    /// `StoreError::ReservedMetadataKey` before anything is deleted. The layer kind and other metadata stay, so the
    /// file is still an overlay, now unpinned, and graph reads return `GraphError::StaleLayer` until `write_batch_pinned` (or a
    /// `write_batch_with_metadata` carrying the pin) sets a pin. The base is not touched, so a removed key's merged
    /// read falls through to the base (server spec rule 11: the sync writes only to the overlay).
    pub fn clear_overlay_removing(&self, removed: &[&str]) -> Result<(), StoreError> {
        check_removed_metadata(&[], removed)?;
        store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            for table in OVERLAY_TABLES {
                rows.delete(table, &StoragePredicate::IsTrue).map_err(StoreError::Kit)?;
            }
            delete_metadata(rows, BASE_CONTENT_REVISION_KEY)?;
            for key in removed {
                delete_metadata(rows, key)?;
            }
            Ok(())
        })
    }

    /// Write `batch` into the overlay and pin it to the base content `revision`, in one overlay write transaction
    /// (`LayeredStore::write_batch_with_metadata`): the rows and the pin land together or, on an error, neither does,
    /// so the overlay never claims a revision whose rows it lacks (server spec rule 11). An empty `batch` replaces the
    /// pin alone: the commit moves the overlay's revision (`Store::revision`), so a `read_one_state` it lands in reads
    /// again (server spec rule 54), and not its content revision, so an overlay above this one stays current.
    pub fn write_batch_pinned(&self, batch: &StoreBatch, revision: u64) -> Result<BatchReport, StoreError> {
        self.write_batch_with_metadata(batch, &[(BASE_CONTENT_REVISION_KEY, &revision.to_string())], now_millis())
    }

    /// Write `batch` as `FileWrites::write_batch` does on this stack (`write_merged_rows`) and set each (key, value)
    /// of `metadata` in the overlay's own metadata, stamped `updated_at`, in one overlay write transaction: all of it
    /// or, on an error, none of it. The layered form of `Store::write_batch_with_metadata`; the base is never
    /// written. A read-only layer is `StoreError::ReadOnly` (`write_shadow`), and like the other writes it does not
    /// check the pin.
    pub fn write_batch_with_metadata(
        &self,
        batch: &StoreBatch,
        metadata: &[(&str, &str)],
        updated_at: i64,
    ) -> Result<BatchReport, StoreError> {
        let shadow = self.stack.write_shadow()?;
        store_handle::database(&self.stack.overlay).write_transaction(|rows| {
            let report = write_merged_rows(rows, &*self.stack.base, &shadow, batch)?;
            for (key, value) in metadata {
                upsert_metadata(rows, key, value, updated_at)?;
            }
            Ok(report)
        })
    }
}
