use crate::Connection;
use crate::Database;
use persistence_kit::RowStore;
use persistence_kit::Storage;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use store_kit::kit_error;
use store_kit::kit_storage;
use store_kit::StoreError;
use store_revisions::bump_counter;
use store_revisions::bump_revision;
use store_revisions::in_transaction;
use store_revisions::read_counter;
use store_revisions::read_revision;
use store_revisions::ChangeCountingRows;
use store_revisions::CONTENT_REVISION_KEY;
use store_schema::store_schema;

impl Database {
    /// Refuse a reader (`StoreError::ReadOnly`), then run `work` on the connection's rows in one transaction
    /// (`in_transaction`): all of it or, on an error, none of it. `work` writes through `ChangeCountingRows`, which
    /// notes whether it changed index content. When `work` succeeds, in the same transaction, the revision counter
    /// moves on (`bump_revision`), so `Database::revision` changes exactly when a write transaction commits; and, only
    /// when the work changed index content, the content revision moves on too (`bump_counter` on
    /// `CONTENT_REVISION_KEY`, read by `Database::content_revision`). An error from `work` or either bump rolls all of
    /// it back, and a failed `COMMIT` leaves both counters where they were. After a failed `COMMIT` the Kit issues a
    /// `ROLLBACK` (ignoring its failure) and the connection is replaced (`Database::reconnect`), so the next write starts
    /// on a fresh connection; the commit's error is returned either way. A reconnect that fails is not reported here:
    /// the store then keeps the old connection.
    pub fn write_transaction<T>(
        &self,
        work: impl FnOnce(&dyn RowStore) -> Result<T, StoreError>,
    ) -> Result<T, StoreError> {
        self.require_writer()?;
        let storage = self.storage();
        let rows = self.rows();
        let mut commit_failed = false;
        let result = in_transaction(
            storage.as_ref(),
            || {
                let counting = ChangeCountingRows::new(rows.as_ref());
                let value = work(&counting)?;
                bump_revision(rows.as_ref())?;
                if counting.changed() {
                    bump_counter(rows.as_ref(), CONTENT_REVISION_KEY)?;
                }
                Ok(value)
            },
            || commit_failed = true,
        );
        drop(rows);
        drop(storage);
        if commit_failed {
            let _ = self.reconnect();
        }
        result
    }

    /// Open a new connection to the file, with the same busy timeout, put it in place of the current one and close
    /// the current one. Closing a SQLite connection rolls back any transaction still open on it and frees the write
    /// lock. The store calls it after a failed `COMMIT`
    /// (`Database::write_transaction`), so the next write starts on a fresh connection.
    ///
    /// The old connection closes only when every handle from `Database::storage` and `Database::rows` is dropped, so the
    /// caller drops its own first. The Kit's `open` runs on the new connection after the old one is gone: it writes, and
    /// would otherwise wait for the lock an open transaction on the old connection holds.
    pub fn reconnect(&self) -> Result<(), StoreError> {
        // Memo ownership follows this Store's current connection, never a replacement.
        let drop_memos = || {
            *self.dominant_file_memo.lock().unwrap_or_else(|e| e.into_inner()) = None;
            *self.name_substring_memo.lock().unwrap_or_else(|e| e.into_inner()) = None;
        };
        drop_memos();
        let storage = kit_storage(&self.path, self.busy_timeout_secs)?;
        let fresh = Connection { rows: storage.row_store(), storage: Arc::new(storage) };
        let stale = std::mem::replace(&mut *self.lock_connection(), fresh);
        drop(stale);
        // The generation moves only once the new connection is in place, and the memos clear again after it: a read
        // that loaded the old generation either sees the new one and inserts nothing, or inserted before this clear
        // drops it; a read that loads the new generation reads through the new connection.
        self.memo_generation.fetch_add(1, Ordering::SeqCst);
        drop_memos();
        self.lock_connection().storage.open(&store_schema()).map_err(|err| kit_error(err, &self.path))
    }

    /// A counter that moves on with each committed write transaction whose work changed a node, edge, reference or
    /// search-count row, or a file row in a column other than `size` and `modified_at` (`ChangeCountingRows`
    /// decides). A stat-only refresh of a file, a delete that matched nothing, a rolled-back or failed commit and
    /// `set_metadata` leave it where it was. 0 on a store no such write has committed to. A reader sees each
    /// commit's value from its next call.
    ///
    /// Equal values mean no index row changed in between; the value itself means nothing else (the first change
    /// starts it from the clock, see `bump_counter`). One primary-key read.
    /// On an overlay write handle (`LayeredStore::into_store`) it answers the overlay's own counter, after the
    /// pin check (`IndexLayer for LayeredStore`).
    pub fn content_revision(&self) -> Result<u64, StoreError> {
        Ok(read_counter(self.rows().as_ref(), CONTENT_REVISION_KEY)?.unwrap_or(0))
    }

    /// A counter that moves on with every committed `Database::write_transaction`, whether or not it changed a row:
    /// each `write_batch`, `replace_file_rows`, `delete_file_rows`, `delete_edges_by_id`,
    /// `replace_edges_with_references`, `park_references`, `requeue_parked_references`,
    /// `requeue_parked_references_by_language`, `requeue_retryable_parked_references`, `delete_references_by_row_id`,
    /// `persist_resolve_batch`, `replace_synthesized_edges`, `fill_search_counts`, `finish_index_job` and
    /// `finish_index_job_removing` that commits.
    /// A rolled-back or failed commit does not move it; `set_metadata` and `begin_index_job` do not either (they are
    /// not write transactions). 0 on a store no write has committed to. A reader sees each commit's value from its
    /// next call.
    ///
    /// Equal values mean no write committed in between; the value itself means nothing else (the first commit
    /// starts it from the clock, see `bump_counter`). One primary-key read. On an overlay write handle
    /// (`LayeredStore::into_store`) it answers the overlay's own counter while its pin is current (`IndexLayer for
    /// LayeredStore`).
    pub fn revision(&self) -> Result<u64, StoreError> {
        Ok(read_revision(self.rows().as_ref())?.unwrap_or(0))
    }
}
