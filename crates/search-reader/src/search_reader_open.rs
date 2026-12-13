//! `SearchReader::open`.

use std::path::Path;

use persistence_kit::Storage;
use store::location::admit_existing;

use super::admit_error_text::admit_error_text;
use super::file_identity::file_identity;
use super::reader_busy_timeout::READER_BUSY_TIMEOUT_SECS;
use super::search_reader::SearchReader;
use search_sidecar::read_search_meta;
use search_sidecar::search_sidecar_path;
use search_sidecar::OLDEST_READABLE_SEARCH_SCHEMA_VERSION;
use search_sidecar::SEARCH_KIT_ID;
use search_sidecar::SEARCH_SCHEMA_VERSION;

impl SearchReader {
    /// Open the search sidecar of the index at `db_path` for reading. `Ok(None)` means search has no sidecar and
    /// searches as the fork does with FTS5 unavailable (LIKE and fuzzy only): no sidecar file, a sidecar of a format
    /// version it cannot read, or one with no corpus yet (the writer has not finished a rebuild or a commit). An error is a
    /// sidecar that is there but cannot be read.
    ///
    /// A missing sidecar is not created: store's `admit_existing` opens only an existing file. The `file_identity`
    /// check after the open answers `None` when another file took the path meanwhile (a discard and a new writer's
    /// file), so the identity the reader keeps is that of the file it opened.
    pub fn open(db_path: &Path) -> Result<Option<SearchReader>, String> {
        let sidecar = search_sidecar_path(db_path);
        let Some(identity) = file_identity(&sidecar) else {
            return Ok(None);
        };
        let Some(storage) = admit_existing(&sidecar, READER_BUSY_TIMEOUT_SECS)
            .map_err(|err| admit_error_text(&sidecar, err))?
        else {
            return Ok(None);
        };
        if file_identity(&sidecar) != Some(identity) {
            return Ok(None);
        }
        let version = storage
            .current_schema_version_for(SEARCH_KIT_ID)
            .map_err(|err| format!("search sidecar: reading its version: {err}"))?;
        if !(OLDEST_READABLE_SEARCH_SCHEMA_VERSION..=SEARCH_SCHEMA_VERSION).contains(&version) {
            return Ok(None);
        }
        let rows = storage.row_store();
        if read_search_meta(rows.as_ref())?.is_none() {
            return Ok(None);
        }
        let mut reader = SearchReader {
            sidecar,
            identity,
            _storage: storage,
            rows,
            view: None,
        };
        reader.refresh()?;
        Ok(Some(reader))
    }
}
