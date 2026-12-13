//! `admit_writer_sidecar`: the writer's read-only look at its sidecar, which creates no sidecar; its only write to it is SQLite's crash recovery of a hot
//! `-journal`, and an empty `-wal` and `-shm` may appear beside it.

use super::writer_handles::WRITER_BUSY_TIMEOUT_SECS;
use persistence_kit::Storage;
use search_sidecar::sidecar_not_utf8_text;
use search_sidecar::sidecar_opening_text;
use search_sidecar::OLDEST_READABLE_SEARCH_SCHEMA_VERSION;
use search_sidecar::SEARCH_KIT_ID;
use search_sidecar::SEARCH_SCHEMA_VERSION;
use std::path::Path;
use std::sync::Arc;
use store::location::{admit_existing, AdmitError};

/// The sidecar at `sidecar`, opened through store's `admit_existing` for reads only: `Ok(None)` when no file is there
/// or it holds no search schema yet (a version below `OLDEST_READABLE_SEARCH_SCHEMA_VERSION`). A sidecar a newer
/// Tessera wrote is refused (`check_sidecar_version`). The writer reads through it while its own connections are
/// closed, so a read never creates the sidecar, switches it to WAL or migrates it; the first write does that. Store's
/// `admit_existing` may leave an empty `-wal` and a `-shm` beside a WAL-mode file.
pub(super) fn admit_writer_sidecar(sidecar: &Path) -> Result<Option<Arc<dyn Storage>>, String> {
    let admitted = admit_existing(sidecar, WRITER_BUSY_TIMEOUT_SECS).map_err(|err| match err {
        AdmitError::NotUtf8 => sidecar_not_utf8_text(sidecar),
        AdmitError::Kit(err) => sidecar_opening_text(sidecar, err),
    })?;
    let Some(storage) = admitted else {
        return Ok(None);
    };
    if check_sidecar_version(&storage, sidecar)? < OLDEST_READABLE_SEARCH_SCHEMA_VERSION {
        return Ok(None);
    }
    Ok(Some(Arc::new(storage)))
}

/// The search format version recorded in the sidecar at `sidecar`, read through `storage`; an error when it is above
/// `SEARCH_SCHEMA_VERSION` (a newer Tessera wrote it), or when the version cannot be read.
pub(super) fn check_sidecar_version(storage: &dyn Storage, sidecar: &Path) -> Result<i32, String> {
    let recorded = storage
        .current_schema_version_for(SEARCH_KIT_ID)
        .map_err(|err| format!("search sidecar: reading its version: {err}"))?;
    if recorded > SEARCH_SCHEMA_VERSION {
        return Err(format!(
            "search sidecar: {} is format {recorded}, newer than this Ting's {SEARCH_SCHEMA_VERSION}",
            sidecar.display()
        ));
    }
    Ok(recorded)
}
