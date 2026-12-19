//! `LayeredStore::into_store`: the overlay write handle, a `Store` that answers for the whole stack.

use std::sync::atomic::AtomicU64;
use std::sync::Mutex;

use super::layered_store::LayeredStore;
use crate::database::base::connection::Connection;
use crate::database::base::store::Store;
use crate::database::wal::wal_heal_thread::WalHealThread;

impl LayeredStore {
    /// This stack as a `Store`, so code that runs on `&Store` (sync's engine) runs on an overlay. Every `Store`
    /// method with a counterpart on the layered read traits (`IndexRead`, `SegmentVocabReads`, `SyncReads`) answers
    /// the stack's merged view through that trait's `LayeredStore` impl, and every one with a counterpart on the
    /// write traits (`FileWrites`, `EdgeWrites`, `ReferenceWrites`, `MetadataWrites`, `SynthesisWrites`) writes the
    /// overlay only, never the base (`set_metadata` refuses `BASE_CONTENT_REVISION_KEY`; `max_edge_id`, a read,
    /// answers the merged watermark), as do the segment vocabulary's heal, clear and prune. The row-id calls, inherent on `Store` (`replace_edges_with_references`,
    /// `persist_resolve_batch`, `park_references`, `delete_edges_by_id`, `delete_references_by_row_id`, and the
    /// resolution-edge reads `resolution_edges_by_source_language`, `resolution_edges_by_target_name`,
    /// `resolution_edges_through`), take and hand out layered row ids and act on the merged view, writing the overlay
    /// only: a base reference they write is copied into the overlay with its key hidden, a base edge they delete is
    /// hidden by its key, and no base row id is written into the overlay. `Store::failed_references_with_full_name` answers the merged view in layered row ids. `Store::completion`, with no counterpart on
    /// the layered read traits, folds the stack (`LayeredStore::completion`). Any other `Store` method answers
    /// the overlay file alone. The handle has the overlay's path, writability and busy timeout, and its connection is
    /// the overlay's (`Store::lock_connection`); it starts no WAL heal of its own. `Store::close` on it closes the
    /// overlay.
    pub fn into_store(self) -> Store {
        let overlay = &self.overlay;
        let connection = Connection {
            storage: overlay.storage(),
            rows: overlay.rows(),
        };
        Store {
            connection: Mutex::new(connection),
            path: overlay.path.clone(),
            writable: overlay.writable,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            synth_touch_memo: Mutex::new(None),
            file_paths_memo: Mutex::new(None),
            memo_generation: AtomicU64::new(0),
            busy_timeout_secs: overlay.busy_timeout_secs,
            wal_heal: WalHealThread::idle(),
            layer: Some(Box::new(self)),
        }
    }
}
