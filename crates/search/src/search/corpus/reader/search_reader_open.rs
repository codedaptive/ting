use std::path::Path;

use persistence_kit::Storage;
use store::location::admit_existing;

use super::admit_error_text::admit_error_text;
use ::shared::file_identity;
use super::reader_busy_timeout::READER_BUSY_TIMEOUT_SECS;
use super::search_reader::SearchReader;
use crate::search::corpus::oldest_readable_search_schema_version::OLDEST_READABLE_SEARCH_SCHEMA_VERSION;
use crate::search::corpus::read_search_meta::read_search_meta;
use crate::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;
use crate::search::corpus::search_sidecar_path::search_sidecar_path;

impl SearchReader {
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
            matched_stamp: None,
        };
        reader.refresh()?;
        Ok(Some(reader))
    }
}
