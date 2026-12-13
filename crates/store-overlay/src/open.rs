use crate::LayeredStore;
use std::path::Path;
use std::time::Duration;
use store_bm25::clear_search_counts_pending;
use store_connection::WRITER_BUSY_TIMEOUT_SECS;
use store_handle::Store;
use store_kit::StoreError;
use store_revisions::now_millis;
use store_schema::BASE_CONTENT_REVISION_KEY;
use store_schema::LAYER_KIND_KEY;
use store_schema::LAYER_KIND_OVERLAY;
use store_graph_adapter::native::OverlayBase;

impl LayeredStore {
    /// Create an overlay file at `overlay_path` over `base`: a new store file (and its folder when missing), marked
    /// `LAYER_KIND_OVERLAY` and pinned to `base`'s current content revision, so the new, empty overlay is current.
    /// A path where anything already exists is `StoreError::LayerExists` and is left as it is: an existing index is
    /// never turned into an overlay, and an existing overlay is rebuilt with `LayeredStore::clear_overlay_removing`
    /// instead. The base's revision is read before the file is made, so a failing base creates nothing. The kind is
    /// written before the pin: a create that stops between them leaves an unpinned overlay, which reads as stale. The
    /// new file's BM25 counts start built (`clear_search_counts_pending` on the pending flag the writer open sets on a
    /// new file): it holds no nodes, so its counts are complete, and every later batch writes its own.
    pub fn create(overlay_path: &Path, base: Box<dyn OverlayBase>) -> Result<LayeredStore, StoreError> {
        if overlay_path.exists() {
            return Err(StoreError::LayerExists { path: overlay_path.to_path_buf() });
        }
        let pin = base.content_revision()?;
        let overlay = Store::open_writer(overlay_path)?;
        clear_search_counts_pending(store_handle::database(&overlay).rows().as_ref())?;
        let now = now_millis();
        overlay.set_metadata(LAYER_KIND_KEY, LAYER_KIND_OVERLAY, now)?;
        overlay.set_metadata(BASE_CONTENT_REVISION_KEY, &pin.to_string(), now)?;
        Ok(LayeredStore::new(overlay, base))
    }

    /// Open the overlay file at `overlay_path` as its writer, over `base`, keeping its rows and its pin as they are.
    /// A path that is not a file is `StoreError::NoIndex` and nothing is created; a file not marked
    /// `LAYER_KIND_OVERLAY` is `StoreError::NotAnOverlay`, refused before anything is written to it. Otherwise this is
    /// `Store::open_writer` (version checks, migrations, the 30 s busy timeout). Whether the pin still matches
    /// `base` is not checked here: each read checks it. `LayeredStore::open_reader` is the read-only open.
    pub fn open(overlay_path: &Path, base: Box<dyn OverlayBase>) -> Result<LayeredStore, StoreError> {
        if !overlay_path.is_file() {
            return Err(StoreError::NoIndex { path: overlay_path.to_path_buf() });
        }
        let overlay = store_connection::Database::open_layer_writer(
            overlay_path,
            Duration::from_secs_f64(WRITER_BUSY_TIMEOUT_SECS),
            true,
        )?;
        Ok(LayeredStore::new(store_handle::from_database(overlay), base))
    }

    /// Open the overlay file at `overlay_path` read-only over `base`, as `Store::open_reader` opens an index: no Kit
    /// `open`, so no DDL and no migration; no WAL heal; the reader busy timeout. It refuses:
    /// - a path that is not a file: `StoreError::NoIndex`, and nothing is created;
    /// - a file recording a version but not marked `LAYER_KIND_OVERLAY`: `StoreError::NotAnOverlay`, at any version;
    /// - then a recorded version other than `STORE_SCHEMA_VERSION`: `StoreError::SchemaVersion` (a reader does not
    ///   migrate an older overlay; its writer, `LayeredStore::open`, does);
    /// - contention past the reader busy timeout: a retryable `StoreError::Kit`.
    ///
    /// The overlay is opened with `writable` false, and every layered write reaches `require_writer` before it reads
    /// the base (`write_shadow`) or writes, so every write through it is `StoreError::ReadOnly`. Whether the pin still
    /// matches `base` is not checked here: each read checks it (`StoreError::StaleLayer`).
    pub fn open_reader(overlay_path: &Path, base: Box<dyn OverlayBase>) -> Result<LayeredStore, StoreError> {
        let overlay = store_connection::Database::open_layer_reader(overlay_path, true)?;
        Ok(LayeredStore::new(store_handle::from_database(overlay), base))
    }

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
    /// the overlay's; it starts no WAL heal of its own. `Store::close` on it closes the
    /// overlay.
    pub fn into_store(self) -> Store {
        store_handle::from_layer(Box::new(self))
    }
}
