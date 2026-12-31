//! `admit_writer_sidecar`: the writer's read-only look at its sidecar, which creates no sidecar; its only write to it is SQLite's crash recovery of a hot
//! `-journal`, and an empty `-wal` and `-shm` may appear beside it.

use std::path::Path;
use std::sync::Arc;

use persistence_kit::Storage;
use store::location::{admit_existing, AdmitError};

use super::check_sidecar_version::check_sidecar_version;
use super::writer_busy_timeout::WRITER_BUSY_TIMEOUT_SECS;
use crate::search::corpus::oldest_readable_search_schema_version::OLDEST_READABLE_SEARCH_SCHEMA_VERSION;
use crate::search::corpus::sidecar_not_utf8_text::sidecar_not_utf8_text;
use crate::search::corpus::sidecar_opening_text::sidecar_opening_text;

/// The sidecar at `sidecar`, opened through store's `admit_existing` for reads only: `Ok(None)` when no file is there
/// or it holds no search schema yet (a version below `OLDEST_READABLE_SEARCH_SCHEMA_VERSION`). A sidecar a newer
/// Ting wrote is refused (`check_sidecar_version`). The writer reads through it while its own connections are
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
