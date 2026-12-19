//! `Store`: an open index database.

use std::path::PathBuf;
use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

use crate::database::base::connection::Connection;
use crate::database::explore::name_substring_index::NameSubstringIndex;
use crate::database::explore::DominantFileResult;
use crate::database::overlay::LayeredStore;
use crate::database::synthesis::SynthTouchCache;
use crate::database::wal::wal_heal_thread::WalHealThread;

/// Tessera's index database at one path, open on one PersistenceKit SQLite connection. A writer
/// (`Store::open_writer`, the builder) creates or migrates the file and may write; a reader (`Store::open_reader`,
/// the server) writes no rows, schema or version; its Kit connection switches a non-WAL SQLite file to WAL. Both
/// refuse an overlay's file (`StoreError::OverlayNeedsBase`), which opens only as a `LayeredStore` over its base; the
/// overlay write handle, a `Store` that answers for a whole stack (`Store::layer`), is made by `LayeredStore::into_store`.
/// Calls on one `Store` share its one connection but are not all serialised against each other.
/// The connection lock is held for operations including the handle clones (`Store::storage`, `Store::rows`),
/// the swap in `Store::reconnect`, `Store::wal_size_bytes` and `Store::truncate_wal`.
/// A server that wants reads side by side opens several readers.
pub struct Store {
    /// The connection, behind a lock so a writer can replace it after a failed `COMMIT` (`Store::reconnect`).
    pub(in crate::database) connection: Mutex<Connection>,
    /// The database file.
    pub(in crate::database) path: PathBuf,
    /// Whether this store was opened as the writer.
    pub(in crate::database) writable: bool,
    /// A reader-only dominant-file answer (including None), tagged with the committed graph revision. Its lock is
    /// held only to read or insert the entry, never across the computation.
    pub(in crate::database) dominant_file_memo:
        Mutex<Option<(u64, Option<DominantFileResult>)>>,
    /// Supported-name index (including an unindexable state), reader-only and revision-keyed, shared between
    /// readers. Its lock is held only to read or insert the entry, never across the build, scan or rehydration.
    /// Each SQL call still takes PersistenceKit's per-connection lock, so freeing the memo locks does not make SQL
    /// overlap.
    pub(in crate::database) name_substring_memo:
        Mutex<Option<(u64, Option<Arc<NameSubstringIndex>>)>>,
    pub(in crate::database) synth_touch_memo: Mutex<Option<(u64, Arc<SynthTouchCache>)>>,
    pub(in crate::database) file_paths_memo: Mutex<Option<(u64, u64, Arc<[String]>)>>,
    /// Bumped by `Store::reconnect`. A memo insert happens only if this counter is unchanged since that read began, so a read
    /// that straddles a reconnect never leaves an entry behind.
    pub(in crate::database) memo_generation: AtomicU64,
    /// SQLite's busy timeout on the connection, in seconds, which `Store::reconnect` gives the new one.
    pub(in crate::database) busy_timeout_secs: f64,
    /// The writer open's optional Kit maintenance checkpoint worker, joined at close or when this field drops.
    pub(in crate::database) wal_heal: WalHealThread,
    /// On an overlay write handle (`LayeredStore::into_store`), the stack this store answers for: each method with a
    /// layered-trait counterpart answers the stack's merged view or writes only the overlay, and so do the row-id
    /// writes, the resolution-edge reads and `failed_references_with_full_name`, in layered row ids; `None` on every other store.
    /// The `LayeredStore`'s own overlay `Store` is never a handle.
    pub(in crate::database) layer: Option<Box<LayeredStore>>,
}
