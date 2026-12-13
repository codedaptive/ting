use crate::require_recorded_kind;
use crate::Connection;
use crate::Database;
use persistence_kit::Storage;
use std::path::Path;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::sync::Mutex;
use store_kit::kit_storage;
use store_kit::StoreError;
use store_kit::READER_BUSY_TIMEOUT_SECS;
use store_schema::STORE_KIT_ID;
use store_schema::STORE_SCHEMA_VERSION;
use store_wal::WalHealThread;

impl Database {
    /// Open the store file at `path` for reading. The reader writes no rows, schema or version.
    /// A reader starts no Kit WAL maintenance: only writer opens heal oversized WALs, as in the fork.
    /// - a path that is not a file at the initial check is `StoreError::NoIndex`; if the file is removed after
    ///   that check, the Kit may create an empty one;
    /// - a file SQLite reports as NOTADB is `StoreError::SchemaVersion` with `found: 0`;
    /// - contention past the reader's busy timeout is a retryable `StoreError::Kit`;
    /// - invalid paths and WSL shared-index errors are preserved; other Kit constructor failures, including
    ///   corrupt files it refuses, are `StoreError::Unreadable`;
    /// - the Kit connection switches a rollback-mode or empty SQLite file to WAL (a known difference from the fork).
    ///   Without a store version it then reads as version 0; a rollback-mode store at this version opens.
    ///   SQLite may create WAL/shared-memory sidecars;
    /// - the Kit's `open` is not called, because it writes on every call and waits for the writer's lock
    ///   (design note, section 6). Without it the Kit decodes INTEGER as `Int` and TEXT as `Text`, which is every
    ///   store column;
    /// - the Kit reads the recorded version without DDL. When one is recorded (above 0), a file whose layer kind is
    ///   not the one asked for is refused first, by `require_layer_kind`: `overlay: false` refuses an overlay with
    ///   `StoreError::OverlayNeedsBase`, `overlay: true` refuses anything else with `StoreError::NotAnOverlay`. A busy
    ///   kind read is the retryable `StoreError::Kit`; any other failed kind read is returned at
    ///   `STORE_SCHEMA_VERSION` and ignored at another version, which the next check refuses;
    /// - then a version other than `STORE_SCHEMA_VERSION` is `StoreError::SchemaVersion`: 0 when no store version
    ///   could be read (not a Ting index, or unreadable), lower for one the builder has not migrated yet, higher
    ///   for one a newer Ting wrote.
    pub fn open_layer_reader(path: &Path, overlay: bool) -> Result<Database, StoreError> {
        if !path.is_file() {
            return Err(StoreError::NoIndex { path: path.to_path_buf() });
        }
        let refused = |found| StoreError::SchemaVersion { found, expected: STORE_SCHEMA_VERSION };
        let storage = kit_storage(path, READER_BUSY_TIMEOUT_SECS).map_err(|error| match error {
            error if error.is_not_a_database() => refused(0),
            error if error.is_busy() => error,
            StoreError::Kit(error) => StoreError::Unreadable { path: path.to_path_buf(), reason: error.to_string() },
            error => error,
        })?;
        let found = storage.current_schema_version_for(STORE_KIT_ID).map_err(StoreError::Kit)?;
        if found > 0 {
            require_recorded_kind(&storage, path, overlay, found)?;
        }
        if found != STORE_SCHEMA_VERSION {
            return Err(refused(found));
        }
        Ok(Database {
            connection: Mutex::new(Connection { rows: storage.row_store(), storage: Arc::new(storage) }),
            path: path.to_path_buf(),
            writable: false,
            dominant_file_memo: Mutex::new(None),
            name_substring_memo: Mutex::new(None),
            memo_generation: AtomicU64::new(0),
            busy_timeout_secs: READER_BUSY_TIMEOUT_SECS,
            wal_heal: WalHealThread::idle(),
        })
    }

    /// Open the index at `path` for reading: `Database::open_layer_reader`'s open asking for an index, which documents
    /// the rest. An overlay at any recorded version is `StoreError::OverlayNeedsBase`: it opens only as a
    /// `LayeredStore` over its base (`LayeredStore::open` or `LayeredStore::open_reader`).
    pub fn open_reader(path: &Path) -> Result<Database, StoreError> {
        Database::open_layer_reader(path, false)
    }
}
