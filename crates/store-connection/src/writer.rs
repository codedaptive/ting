use crate::mark_search_counts_pending;
use crate::require_layer_kind;
use crate::Connection;
use crate::Database;
use ::store_schema::store_schema;
use ::store_schema::STORE_KIT_ID;
use ::store_schema::STORE_SCHEMA_VERSION;
use persistence_kit::Storage;
use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use store_kit::kit_error;
use store_kit::kit_storage;
use store_kit::StoreError;
use store_wal::storage_wal_bytes;
use store_wal::WalHealThread;
use store_wal::WAL_HEAL_THRESHOLD_BYTES;

impl Database {
    /// `Database::open_writer_with_busy_timeout`'s open, which documents it, with the file's layer kind checked by
    /// `require_layer_kind`: `overlay: false` (that open) refuses an overlay, `overlay: true` (`LayeredStore::open`)
    /// refuses anything that is not one. The check runs after the too-new version check and before the Kit's
    /// `open`, so a refused file is never written: no table, migration or version is recorded in it. A file with no
    /// store version recorded has no kind yet. Without `overlay`, such a file is a new index: after the version
    /// checks its BM25 counts are flagged pending (`mark_search_counts_pending`) with a direct metadata write, which
    /// moves no revision; an existing file's flag is left as it is. No `Store` is returned until that write succeeds,
    /// so an open that stops before it leaves a version, no flag, no nodes and no count rows: a correct built index,
    /// whose later batches write their nodes' counts.
    pub fn open_layer_writer(path: &Path, busy_timeout: Duration, overlay: bool) -> Result<Database, StoreError> {
        let busy_timeout_secs = busy_timeout.as_secs_f64();
        let storage = kit_storage(path, busy_timeout_secs)?;
        let version = || storage.current_schema_version_for(STORE_KIT_ID).map_err(StoreError::Kit);
        let recorded = version()?;
        if recorded > STORE_SCHEMA_VERSION {
            return Err(StoreError::SchemaVersion { found: recorded, expected: STORE_SCHEMA_VERSION });
        }
        require_layer_kind((recorded > 0).then_some(storage.row_store().as_ref()), path, overlay)?;
        storage.open(&store_schema()).map_err(|err| kit_error(err, path))?;
        let found = version()?;
        if found != STORE_SCHEMA_VERSION {
            return Err(StoreError::SchemaVersion { found, expected: STORE_SCHEMA_VERSION });
        }
        let mut store = Database {
            connection: Mutex::new(Connection { rows: storage.row_store(), storage: Arc::new(storage) }),
            path: path.to_path_buf(),
            writable: true,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            memo_generation: AtomicU64::new(0),
            busy_timeout_secs,
            wal_heal: WalHealThread::idle(),
        };
        if !overlay && recorded == 0 {
            mark_search_counts_pending(store.rows().as_ref())?;
        }
        let wal_bytes = storage_wal_bytes(&store.lock_connection().storage);
        store.wal_heal = WalHealThread::start(path, *WAL_HEAL_THRESHOLD_BYTES, wal_bytes);
        Ok(store)
    }
}

/// How long the writer waits for SQLite's lock. Only another writer holds it for long, and the builder is the only
/// writer, so a long wait is a stuck process, not contention.
pub const WRITER_BUSY_TIMEOUT_SECS: f64 = 30.0;

impl Database {
    /// Open the index at `path` for writing, creating the file and its folder when missing, waiting up to
    /// `WRITER_BUSY_TIMEOUT_SECS` (30 s) for SQLite's lock. Everything else is
    /// `Database::open_writer_with_busy_timeout`.
    pub fn open_writer(path: &Path) -> Result<Database, StoreError> {
        Database::open_writer_with_busy_timeout(path, Duration::from_secs_f64(WRITER_BUSY_TIMEOUT_SECS))
    }
}

impl Database {
    /// Open the index at `path` for writing, creating the file and its folder when missing, with SQLite's busy
    /// timeout set to `busy_timeout`: how long this open and every later call wait for a lock another connection
    /// holds before failing with an error whose `StoreError::is_busy` is true. A caller that retries with its own
    /// backoff passes a short one; `Database::open_writer` passes 30 s. The connection a failed `COMMIT` makes the
    /// store open again (`Database::reconnect`) gets the same timeout.
    ///
    /// A file recorded at a version above `STORE_SCHEMA_VERSION` (a newer Ting wrote it) is refused with
    /// `StoreError::SchemaVersion` before PersistenceKit's `open` runs, so this version's tables are never written
    /// into it. A file whose `LAYER_KIND_KEY` is `LAYER_KIND_OVERLAY` is then refused with
    /// `StoreError::OverlayNeedsBase`, also before the Kit's `open`: an overlay opens only as a `LayeredStore` over
    /// its base. Otherwise the Kit's `open` creates the store's tables and indexes, replays any pending migrations
    /// and records the version.
    ///
    /// After both version checks and the Kit open succeed, a new file (no store version recorded before the Kit
    /// open) gets `search_counts_pending` set with one metadata write outside any write transaction, so neither
    /// revision moves: its batches then write no BM25 counts and the count reads refuse until
    /// `Store::fill_search_counts` builds them. An existing file is never flagged here, and a flag already set (a new
    /// index not filled yet, or the version 3 migration's on an index with nodes) stays set: this open builds no
    /// counts.
    ///
    /// Then one Kit stats call measures the WAL on the writer's own connection (extra PRAGMA reads and a WAL
    /// metadata lookup; an error is a missed heal). An oversized WAL can start an off-thread heal: the Kit's
    /// `perform_maintenance`, cancelled before VACUUM after its TRUNCATE checkpoint phase. Concurrent opens with
    /// equal paths share a heal of up to three passes; close or drop joins the worker if one started.
    /// Contention or a maintenance refusal never fails this open. The Kit sets
    /// `journal_size_limit` (64 MiB) on every connection it opens.
    pub fn open_writer_with_busy_timeout(path: &Path, busy_timeout: Duration) -> Result<Database, StoreError> {
        Database::open_layer_writer(path, busy_timeout, false)
    }
}
