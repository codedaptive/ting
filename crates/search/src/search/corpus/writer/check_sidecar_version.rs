//! `check_sidecar_version`: refuse a sidecar a newer Ting wrote.

use std::path::Path;

use persistence_kit::Storage;

use crate::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;

/// The search format version recorded in the sidecar at `sidecar`, read through `storage`; an error when it is above
/// `SEARCH_SCHEMA_VERSION` (a newer Ting wrote it), or when the version cannot be read.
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
