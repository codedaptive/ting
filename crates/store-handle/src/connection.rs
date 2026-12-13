use crate::from_database;
use crate::Source;
use crate::Store;
use std::path::Path;
use std::time::Duration;
use store_connection::Database;
use store_kit::StoreError;
use store_wal::TruncateOutcome;

impl Store {
    /// Open the index at `path` for reading: `Database::open_layer_reader`'s open asking for an index, which documents
    /// the rest. An overlay at any recorded version is `StoreError::OverlayNeedsBase`: it opens only as a
    /// `LayeredStore` over its base (`LayeredStore::open` or `LayeredStore::open_reader`).
    pub fn open_reader(path: &Path) -> Result<Store, StoreError> {
        Database::open_reader(path).map(from_database)
    }

    /// Open the index at `path` for writing, creating the file and its folder when missing, waiting up to
    /// `WRITER_BUSY_TIMEOUT_SECS` (30 s) for SQLite's lock. Everything else is
    /// `Store::open_writer_with_busy_timeout`.
    pub fn open_writer(path: &Path) -> Result<Store, StoreError> {
        Database::open_writer(path).map(from_database)
    }

    /// Open the index at `path` for writing, creating the file and its folder when missing, with SQLite's busy
    /// timeout set to `busy_timeout`: how long this open and every later call wait for a lock another connection
    /// holds before failing with an error whose `StoreError::is_busy` is true. A caller that retries with its own
    /// backoff passes a short one; `Store::open_writer` passes 30 s. The connection a failed `COMMIT` makes the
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
    pub fn open_writer_with_busy_timeout(path: &Path, busy_timeout: Duration) -> Result<Store, StoreError> {
        Database::open_writer_with_busy_timeout(path, busy_timeout).map(from_database)
    }

    /// The database file this store has open.
    pub fn path(&self) -> &Path {
        self.db().path()
    }

    /// The version PersistenceKit recorded for the store's kit id: `STORE_SCHEMA_VERSION` for any store that opened.
    pub fn schema_version(&self) -> Result<i32, StoreError> {
        self.db().schema_version()
    }

    /// Close the store. PersistenceKit's `close` buffers nothing and the connection closes when the store and every
    /// handle from `Database::storage` and `Database::rows` are dropped; this consumes the store, so dropping a store
    /// closes it just as well; this says so at the call site and reports the Kit's answer. Closing or dropping a
    /// writer waits for its background WAL heal if one was started. The worker uses the Kit's maintenance checkpoint phase and never runs VACUUM.
    /// Closing an overlay handle closes its writer and drops the base.
    pub fn close(self) -> Result<(), StoreError> {
        match self.source {
            Source::File(db) => db.close(),
            Source::Layer(layer) => layer.close_overlay(),
        }
    }

    /// Fold the WAL into the database and truncate it to zero bytes, on a writer only (a reader gets
    /// `StoreError::ReadOnly`). It runs `Storage::with_bulk_writes` on an empty block, so the bracket's close does
    /// the fold and leaves the resting auto-checkpoint in force. Inside an open bulk bracket (`Store::with_cold_build`)
    /// it does nothing, and that bracket's close folds. A bracket that fails to open or close returns
    /// `StoreError::Kit`.
    ///
    /// A connection holding a read transaction makes the checkpoint stop short after the writer's busy timeout, and
    /// it still returns `Ok`: check `Store::wal_size_bytes` for the result. Store readers (`Store::open_reader`) hold
    /// no read transaction between calls, so a caller can fold at any point where none of its readers is mid-call.
    /// Call it outside any write transaction.
    pub fn fold_wal(&self) -> Result<(), StoreError> {
        self.db().fold_wal()
    }

    /// Run the Kit's TRUNCATE checkpoint on a writer, stopping before VACUUM.
    ///
    /// `Checkpointed` means the checkpoint ran; it may have been busy, so it does not mean the WAL is empty.
    /// `Refused` means the result did not establish that the checkpoint ran. A reader runs no Kit maintenance;
    /// an open write transaction, insufficient disk capacity or another Kit refusal prevents the checkpoint.
    /// An unexpected successful maintenance result is also classified as `Refused`.
    ///
    /// For a writer, takes the store's connection lock, so it never overlaps the connection swap inside
    /// `Database::reconnect`. It may run just before the swap on the old connection, or just after it on the new
    /// one before that connection's Kit `open`; both are safe. It does not serialise with row-handle work
    /// (that is how an open transaction makes it `Refused`). Overlapping the writer's heal thread
    /// (own connection) is safe.
    pub fn truncate_wal(&self) -> TruncateOutcome {
        self.db().truncate_wal()
    }

    /// The WAL size as the Kit reports it, reconstructed from whole frames and page size.
    /// Missing statistics or a statistics error mean zero; a header-only WAL also reports zero.
    pub fn wal_size_bytes(&self) -> u64 {
        self.db().wal_size_bytes()
    }
}
