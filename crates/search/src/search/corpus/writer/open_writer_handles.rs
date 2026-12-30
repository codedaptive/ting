//! `open_writer_handles`: open or create the sidecar for writing.

use std::path::Path;
use std::sync::Arc;

use persistence_kit::Storage;

use super::check_sidecar_version::check_sidecar_version;
use super::writer_busy_timeout::WRITER_BUSY_TIMEOUT_SECS;
use super::writer_handles::WriterHandles;
use crate::search::corpus::search_schema::search_schema;
use crate::search::corpus::sidecar_storage::sidecar_storage;

/// Open the sidecar at `sidecar` for writing, creating it when missing. A sidecar a newer Ting wrote is refused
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
