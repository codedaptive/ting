use std::path::Path;

use persistence_kit::Storage;

use super::registry_metadata::registry_metadata;
use crate::database::base::kit_admission::kit_admission;
use crate::database::base::open_writer::WRITER_BUSY_TIMEOUT_SECS;
use crate::schema::{REGISTRY_KIT_ID, REGISTRY_SCHEMA_VERSION};
use crate::StoreError;

pub(super) fn require_version(path: &Path) -> Result<(), StoreError> {
    let missing = || StoreError::NoIndex { path: path.to_owned() };
    if registry_metadata(path)?.len() == 0 {
        return Err(missing());
    }
    let storage = kit_admission(path, WRITER_BUSY_TIMEOUT_SECS)?.ok_or_else(missing)?;
    match storage.current_schema_version_for(REGISTRY_KIT_ID).map_err(StoreError::Kit)? {
        0 => Err(missing()),
        REGISTRY_SCHEMA_VERSION => Ok(()),
        found => Err(StoreError::SchemaVersion { found, expected: REGISTRY_SCHEMA_VERSION }),
    }
}
