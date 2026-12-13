use crate::NameSubstringIndex;
use persistence_kit::RowStore;
use persistence_kit::SqliteStorage;
use persistence_kit::Storage;
use std::path::Path;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::MutexGuard;
use std::sync::PoisonError;
use store_kit::StoreError;
use store_schema::STORE_KIT_ID;
use store_types::DominantFileResult;
use store_wal::WalHealThread;

/// A single index or overlay file. Its row handles share one SQLite connection.
/// Reconnecting after a failed commit clears both reader caches.
pub struct Database {
    /// The connection, behind a lock so a writer can replace it after a failed `COMMIT` (`Database::reconnect`).
    pub(crate) connection: Mutex<Connection>,
    /// The database file.
    pub path: PathBuf,
    /// Whether this store was opened as the writer.
    pub writable: bool,
    /// A reader-only dominant-file answer (including None), tagged with the committed graph revision. Its lock is
    /// held only to read or insert the entry, never across the computation.
    pub dominant_file_memo: Mutex<Option<(u64, Option<DominantFileResult>)>>,
    /// Supported-name index (including an unindexable state), reader-only and revision-keyed, shared between
    /// readers. Its lock is held only to read or insert the entry, never across the build, scan or rehydration.
    /// Each SQL call still takes PersistenceKit's per-connection lock, so freeing the memo locks does not make SQL
    /// overlap.
    pub name_substring_memo: Mutex<Option<(u64, Option<Arc<NameSubstringIndex>>)>>,
    /// Bumped by `Database::reconnect`. A memo insert happens only if this counter is unchanged since that read began, so a read
    /// that straddles a reconnect never leaves an entry behind.
    pub memo_generation: AtomicU64,
    /// SQLite's busy timeout on the connection, in seconds, which `Database::reconnect` gives the new one.
    pub busy_timeout_secs: f64,
    /// The writer open's optional Kit maintenance checkpoint worker, joined at close or when this field drops.
    pub(crate) wal_heal: WalHealThread,
}

impl Database {
    /// The database file this store has open.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// `StoreError::ReadOnly` unless this store was opened with `open_writer`.
    pub fn require_writer(&self) -> Result<(), StoreError> {
        if self.writable {
            Ok(())
        } else {
            Err(StoreError::ReadOnly)
        }
    }

    /// The row interface of the connection the store holds now. The lock is held only to clone the handle, so a
    /// caller keeps the connection open for as long as it keeps the handle.
    pub fn rows(&self) -> Arc<dyn RowStore> {
        self.lock_connection().rows.clone()
    }

    /// The storage of the connection the store holds now, which runs its transactions (`in_transaction`). The lock
    /// is held only to clone the handle, so a caller keeps the connection open for as long as it keeps the handle.
    pub fn storage(&self) -> Arc<SqliteStorage> {
        self.lock_connection().storage.clone()
    }

    /// The connection, locked for as long as the guard lives. The guarded value is only cloned from, swapped
    /// whole, or called into (the Kit keeps its own state consistent), so a panic while it was held leaves no
    /// half-written `Connection`, and a poisoned lock is taken as it is.
    pub(crate) fn lock_connection(&self) -> MutexGuard<'_, Connection> {
        self.connection.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The version PersistenceKit recorded for the store's kit id: `STORE_SCHEMA_VERSION` for any store that opened.
    pub fn schema_version(&self) -> Result<i32, StoreError> {
        self.lock_connection().storage.current_schema_version_for(STORE_KIT_ID).map_err(StoreError::Kit)
    }

    /// Close the store. PersistenceKit's `close` buffers nothing and the connection closes when the store and every
    /// handle from `Database::storage` and `Database::rows` are dropped; this consumes the store, so dropping a store
    /// closes it just as well; this says so at the call site and reports the Kit's answer. Closing or dropping a
    /// writer waits for its background WAL heal if one was started. The worker uses the Kit's maintenance checkpoint phase and never runs VACUUM.
    pub fn close(self) -> Result<(), StoreError> {
        let _ = self.wal_heal.join();
        self.connection.into_inner().unwrap_or_else(PoisonError::into_inner).storage.close().map_err(StoreError::Kit)
    }
}

/// The Kit's storage and its row interface. Both share the one SQLite connection, which closes when the store's
/// `Connection` and every handle cloned from it (`Database::storage`, `Database::rows`) are dropped.
pub(crate) struct Connection {
    /// The Kit's storage; it owns the connection and runs its transactions.
    pub storage: Arc<SqliteStorage>,
    /// The Kit's row interface on that connection.
    pub rows: Arc<dyn RowStore>,
}
