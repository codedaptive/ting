//! `WriterHandles`: the writer's open connections.

use persistence_kit::{RowStore, Storage};
use std::path::Path;
use std::sync::Arc;

use super::admit_writer_sidecar::check_sidecar_version;
use corpus_kit::engine::InvertedIndexStore;
use search_sidecar::delta_path;
use search_sidecar::search_schema;
use search_sidecar::sidecar_storage;

/// What an open `SearchWriter` holds: the sidecar file's PersistenceKit connection and, once opened, the delta
/// tier's (`DeltaHandles`).
pub(super) struct WriterHandles {
    /// The sidecar's storage: it owns the connection `rows` runs on, and its `transaction` (`run_in_transaction`)
    /// runs the writes `commit` and `rebuild` make on that same connection.
    pub(super) storage: Arc<dyn Storage>,
    /// The Kit's row interface on the sidecar file (`storage.row_store()`), for reads and single-statement writes.
    pub(super) rows: Arc<dyn RowStore>,
    /// The delta tier: `None` until the first `commit` opens (and so creates) it, or `rebuild` opens an existing
    /// delta file to empty it (`open_delta`).
    pub(super) delta: Option<DeltaHandles>,
}

impl WriterHandles {
    /// The open delta tier of the sidecar at `sidecar`, opening (and so creating) it on the first call and keeping it
    /// for the next.
    pub(super) fn open_delta(&mut self, sidecar: &Path) -> Result<&DeltaHandles, String> {
        let delta = match self.delta.take() {
            Some(delta) => delta,
            None => open_delta_handles(sidecar)?,
        };
        Ok(self.delta.insert(delta))
    }
}

/// Open the sidecar at `sidecar` for writing, creating it when missing. A sidecar a newer Tessera wrote is refused
/// (`check_sidecar_version`) before the Kit's `open` writes this version's tables into it, migrating an older one. The delta tier is not opened here:
/// the handles start with no delta, and the first `commit` opens (and so creates) it (`WriterHandles::open_delta`),
/// or a rebuild that finds one opens it to empty.
pub(super) fn open_writer_handles(sidecar: &Path) -> Result<WriterHandles, String> {
    let storage = sidecar_storage(sidecar, WRITER_BUSY_TIMEOUT_SECS)?;
    check_sidecar_version(&storage, sidecar)?;
    storage
        .open(&search_schema())
        .map_err(|err| format!("search sidecar: creating its tables: {err}"))?;
    Ok(WriterHandles {
        rows: storage.row_store(),
        storage: Arc::new(storage),
        delta: None,
    })
}

/// The delta file's PersistenceKit connection and the delta tier's Kit store, which runs on that connection.
pub(super) struct DeltaHandles {
    /// The delta file's storage, the one `store` runs on: `commit` opens its transaction on it and posts through
    /// that transaction's row store (`InvertedIndexStore::index_into`).
    pub(super) storage: Arc<dyn Storage>,
    /// The delta tier's postings.
    pub(super) store: InvertedIndexStore,
}

/// Open the delta tier beside `sidecar` (`delta_path`) for writing, creating it when missing. The delta file gets a
/// PersistenceKit connection of its own, which puts it in WAL mode, and the Kit's store runs on that connection, so
/// readers never wait on the writer there either.
pub(super) fn open_delta_handles(sidecar: &Path) -> Result<DeltaHandles, String> {
    let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(
        &delta_path(sidecar),
        WRITER_BUSY_TIMEOUT_SECS,
    )?);
    let store = InvertedIndexStore::open_for_storage(&storage)
        .map_err(|err| format!("search sidecar: opening the delta tier: {err}"))?;
    Ok(DeltaHandles { storage, store })
}

/// Readers take no write lock, so only a second writer holds it for long, and the builder is the only writer: a long
/// wait is a stuck process, not contention.
pub(super) const WRITER_BUSY_TIMEOUT_SECS: f64 = 30.0;
